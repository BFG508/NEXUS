function tbi = computeTBI(nmax, a0, a, mu)
%==========================================================================
% computeTBI: Rough values for a multi-revolution transfer: the middle of
%             each revolution interval in psi, and the time it takes on an
%             orbit with the mean semi-major axis. They do not depend on the
%             transfer geometry, so they are estimates and not bounds.
%             lambertUniVar finds the true minimum time by itself.
%
% Inputs:
%   nmax - Maximum number of revolutions to compute (positive integer)
%   a0   - Initial orbit semi-major axis (km)
%   a    - Final   orbit semi-major axis (km)
%   mu   - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   tbi  - [nmax x 2] array where:
%          tbi(n,1) = middle psi value for n revolutions (-)
%          tbi(n,2) = time of flight at that psi on the mean orbit (s)
%==========================================================================

    %----------------------------- Validation ------------------------------
    if nargin < 4
        error('computeTBI:insufficientInputs', 'Not enough input arguments.');
    end

    if ~isscalar(nmax) || nmax <= 0 || floor(nmax) ~= nmax
        error('computeTBI:badNmax', 'nmax must be a positive integer.');
    end
    if ~isscalar(a0) || ~isscalar(a) || a0 <= 0 || a <= 0
        error('computeTBI:badA', 'a0 and a must be positive scalars (km).');
    end
    if ~isscalar(mu) || mu <= 0
        error('computeTBI:badMu', 'mu must be a positive scalar (km^3/s^2).');
    end

    %--------------------------- Output matrix -----------------------------
    % [nmax x 2]: column 1 = psi, column 2 = time of flight
    tbi = zeros(nmax, 2);

    %--------------------------- Pre-computations --------------------------
    % Average semi-major axis between initial and final orbits (heuristic)
    a_avg = (a0 + a) / 2;
    if a_avg <= 0
        error('computeTBI:badAavg', 'Average semi-major axis must be positive.');
    end

    % Mean orbital period from Kepler's third law: T = 2*pi*sqrt(a^3/mu)
    T_mean = 2 * pi * sqrt(a_avg^3 / mu);

    %----------------------- Loop over revolutions -------------------------
    for n = 1:nmax
        % psi is the squared change in eccentric anomaly. The n-revolution
        % interval runs from (2*pi*n)^2 to (2*pi*(n+1))^2.
        psi = ((2*n + 1) * pi)^2;
        tof_mid = (n + 0.5) * T_mean;

        % Store results
        tbi(n, 1) = psi;
        tbi(n, 2) = tof_mid;
    end
end
