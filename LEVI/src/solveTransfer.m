function result = solveTransfer(requestPath, resultPath)
%==========================================================================
% solveTransfer: Solves one Lambert transfer described by a JSON file.
%
%   solveTransfer('request.json', 'result.json')
%
% The README documents both formats: levi.transfer_request.v1 and
% levi.transfer.v1. An invalid request is an error and writes no file. A valid
% request without a solution writes a result whose status gives the reason.
%==========================================================================
    project = fileparts(fileparts(mfilename('fullpath')));

    request = jsondecode(fileread(requestPath));
    checkFields(request, 'request', ...
        {'schema', 'mu_km3_s2', 'time_of_flight_s', 'direction', 'departure', 'arrival'}, ...
        {'revolutions', 'branch', 'request_id'});
    if ~strcmp(request.schema, 'levi.transfer_request.v1')
        fail('unsupported schema');
    end
    mu = positive(request, 'mu_km3_s2');
    tof = positive(request, 'time_of_flight_s');
    direction = choice(request.direction, 'direction', {'short', 'long'});
    revolutions = 0;
    if isfield(request, 'revolutions')
        revolutions = number(request, 'revolutions');
        if revolutions < 0 || revolutions ~= floor(revolutions)
            fail('revolutions must be an integer, 0 or more');
        end
    end
    branch = 'L';
    if isfield(request, 'branch')
        branch = choice(request.branch, 'branch', {'L', 'H'});
    end
    [r1, body1] = endpoint(request.departure, 'departure', mu);
    [r2, body2] = endpoint(request.arrival, 'arrival', mu);

    dm = upper(direction(1));
    [v1, v2, status, ~, iterations] = lambertUniVar( ...
        r1, r2, zeros(3,1), dm, branch, revolutions, tof, mu);

    result = struct();
    result.schema = 'levi.transfer.v1';
    result.levi_version = strtrim(fileread(fullfile(project, 'VERSION')));
    if isfield(request, 'request_id')
        result.request_id = request.request_id;
    end
    result.status = status;
    result.solver = 'lambertUniVar';
    result.iterations = iterations;
    result.departure_position_km = r1;
    result.arrival_position_km = r2;
    result.departure_velocity_km_s = v1;
    result.arrival_velocity_km_s = v2;
    result.semimajor_axis_km = NaN;
    result.arrival_error_km = NaN;
    if strcmp(status, 'ok')
        energy = norm(v1)^2/2 - mu/norm(r1);
        result.semimajor_axis_km = -mu / (2*energy);
        result.arrival_error_km = norm(kepler(r1, v1, tof, mu) - r2);
    end
    result.departure_delta_v_km_s = norm(v1 - body1);
    result.arrival_delta_v_km_s = norm(body2 - v2);
    result.total_delta_v_km_s = result.departure_delta_v_km_s + result.arrival_delta_v_km_s;

    if nargin > 1
        % NaN becomes null, which is how the format says "not available".
        [file, message] = fopen(resultPath, 'w', 'n', 'UTF-8');
        if file < 0, fail(['cannot write the result: ' message]); end
        closer = onCleanup(@() fclose(file));
        fprintf(file, '%s\n', jsonencode(result, 'PrettyPrint', true));
    end
end

function [r, v] = endpoint(value, name, mu)
% A position with an optional velocity, or the elements of a closed orbit.
    if isstruct(value) && isfield(value, 'position_km')
        checkFields(value, name, {'position_km'}, {'velocity_km_s'});
        r = vector(value, 'position_km', name);
        v = NaN(3,1);
        if isfield(value, 'velocity_km_s')
            v = vector(value, 'velocity_km_s', name);
        end
        if norm(r) == 0, fail([name '.position_km must not be zero']); end
    else
        checkFields(value, name, {'semimajor_axis_km', 'eccentricity', 'inclination_deg', ...
            'raan_deg', 'argument_of_periapsis_deg', 'true_anomaly_deg'}, {});
        angle = @(field) deg2rad(number(value, field));
        e = number(value, 'eccentricity');
        if e < 0 || e >= 1, fail([name '.eccentricity must be from 0 to below 1']); end
        [r, v] = elementsToState(positive(value, 'semimajor_axis_km'), e, ...
            angle('inclination_deg'), angle('raan_deg'), ...
            angle('argument_of_periapsis_deg'), angle('true_anomaly_deg'), mu);
    end
end

function checkFields(value, name, required, optional)
    if ~isstruct(value) || ~isscalar(value), fail([name ' must be a JSON object']); end
    missing = setdiff(required, fieldnames(value));
    if ~isempty(missing), fail([name ' has no field ' missing{1}]); end
    unknown = setdiff(fieldnames(value), [required, optional]);
    if ~isempty(unknown), fail([name ' has the unknown field ' unknown{1}]); end
end

function x = number(value, field)
    x = value.(field);
    if ~isnumeric(x) || ~isscalar(x) || ~isfinite(x), fail([field ' must be a finite number']); end
end

function x = positive(value, field)
    x = number(value, field);
    if x <= 0, fail([field ' must be above 0']); end
end

function x = vector(value, field, name)
    x = value.(field);
    if ~isnumeric(x) || numel(x) ~= 3 || any(~isfinite(x))
        fail([name '.' field ' must have three finite numbers']);
    end
    x = x(:);
end

function x = choice(x, field, allowed)
    if ~ischar(x) || ~ismember(x, allowed)
        fail([field ' must be one of: ' strjoin(allowed, ', ')]);
    end
end

function fail(message)
    error('LEVI:request', 'Invalid transfer request: %s.', message);
end
