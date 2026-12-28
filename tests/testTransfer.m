function tests = testTransfer
% The JSON interface, against published examples.
tests = functiontests(localfunctions);
end

function setupOnce(testCase)
projectDir = fileparts(fileparts(mfilename('fullpath')));
addpath(fullfile(projectDir, 'src'));
testCase.applyFixture(matlab.unittest.fixtures.WorkingFolderFixture);
end

function request = base()
% Vallado, Fundamentals of Astrodynamics and Applications, example 7-5.
request = struct('schema', 'levi.transfer_request.v1', 'mu_km3_s2', 398600.4418, ...
    'time_of_flight_s', 76*60, 'direction', 'short', ...
    'departure', struct('position_km', [15945.34 0 0]), ...
    'arrival', struct('position_km', [12214.83899 10249.46731 0]));
end

function result = solve(request)
if isstruct(request), request = jsonencode(request); end
file = fopen('request.json', 'w'); fprintf(file, '%s', request); fclose(file);
if isfile('result.json'), delete('result.json'); end
solveTransfer('request.json', 'result.json');
result = jsondecode(fileread('result.json'));
end

function testPublishedLambertExample(testCase)
result = solve(base());
verifyEqual(testCase, result.schema, 'levi.transfer.v1');
verifyEqual(testCase, result.status, 'ok');
verifyEqual(testCase, result.departure_velocity_km_s, [2.058913; 2.915965; 0], 'AbsTol', 2e-6);
verifyEqual(testCase, result.arrival_velocity_km_s, [-3.451565; 0.910315; 0], 'AbsTol', 2e-6);
verifyLessThan(testCase, result.arrival_error_km, 1e-3);
% Without the velocity of the bodies there is no delta-v, so it is null.
verifyEmpty(testCase, result.total_delta_v_km_s);
end

function testPublishedElementsExample(testCase)
% Vallado, example 2-6. The book rounds its input to five or six digits.
p = 11067.790; e = 0.83285;
[r, v] = elementsToState(p/(1-e^2), e, deg2rad(87.87), deg2rad(227.89), deg2rad(53.38), deg2rad(92.335), 398600.4418);
verifyEqual(testCase, r, [6525.344; 6861.535; 6449.125], 'RelTol', 1e-4);
verifyEqual(testCase, v, [4.902276; 5.533124; -1.975709], 'RelTol', 1e-4);
end

function testHohmannCostIsTheLimitOfNearbyTransfers(testCase)
% 179.9 degrees between two circles: the cost tends to the Hohmann formula.
mu = 1.3271244e11; a1 = 1.496e8; a2 = 2.279e8; a = (a1+a2)/2;
body = @(radius, nu) struct('semimajor_axis_km', radius, 'eccentricity', 0, 'inclination_deg', 0, ...
    'raan_deg', 0, 'argument_of_periapsis_deg', 0, 'true_anomaly_deg', nu);
request = struct('schema', 'levi.transfer_request.v1', 'mu_km3_s2', mu, ...
    'time_of_flight_s', pi*sqrt(a^3/mu), 'direction', 'short', ...
    'departure', body(a1, 10), 'arrival', body(a2, 189.9), 'request_id', 'hohmann');
result = solve(request);
expected = sqrt(mu/a1)*(sqrt(a2/a)-1) + sqrt(mu/a2)*(1-sqrt(a1/a));
verifyEqual(testCase, result.status, 'ok');
verifyEqual(testCase, result.request_id, 'hohmann');
verifyEqual(testCase, result.total_delta_v_km_s, expected, 'RelTol', 2e-3);
verifyEqual(testCase, result.semimajor_axis_km, a, 'RelTol', 1e-2);
end

function testLongAndMultiRevolutionRequests(testCase)
request = base();
request.direction = 'long';
long = solve(request);
verifyEqual(testCase, long.status, 'ok');
verifyLessThan(testCase, long.departure_velocity_km_s(2), 0);
request = base();
request.time_of_flight_s = 60000;
request.revolutions = 1;
low = solve(request);
request.branch = 'H';
high = solve(request);
verifyEqual(testCase, {low.status, high.status}, {'ok', 'ok'});
verifyGreaterThan(testCase, abs(low.semimajor_axis_km - high.semimajor_axis_km), 1);
end

function testRequestsWithoutASolutionSayWhy(testCase)
request = base();
request.revolutions = 2;
result = solve(request);
verifyNotEqual(testCase, result.status, 'ok');
text = fileread('result.json');
for field = {'departure_velocity_km_s', 'arrival_velocity_km_s'}
    verifyMatches(testCase, text, ['"' field{1} '": \[\s*null,\s*null,\s*null\s*\]']);
end
verifyMatches(testCase, text, '"total_delta_v_km_s": null');
end

function testInvalidRequestsWriteNothing(testCase)
changes = {
    'schema', 'levi.transfer_request.v2'
    'direction', 'fast'
    'direction', 3
    'branch', 'X'
    'revolutions', 0.5
    'time_of_flight_s', 0
    'mu_km3_s2', 'big'
    'departure', struct('position_km', [1 2])
    'departure', struct('position_km', [0 0 0])
    'arrival', struct('semimajor_axis_km', 7000)
    'speed', 1
    };
for k = 1:size(changes, 1)
    request = base();
    request.(changes{k,1}) = changes{k,2};
    verifyError(testCase, @() solve(request), 'LEVI:request', changes{k,1});
    verifyFalse(testCase, isfile('result.json'));
end
verifyError(testCase, @() solve('[1, 2]'), 'LEVI:request');
end
