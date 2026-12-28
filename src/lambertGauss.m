function [v1, v2, deltaV1, deltaV2, deltaV, flag, a, e] = lambertGauss(r1, v1Ini, r2, v2Fin, flightTime, dm, mu)
%==========================================================================
% lambertGauss: Solves Lambert's problem using Gauss' method for an
%               elliptic transfer between two position vectors.
%
% Inputs:
%   r1         - Initial position vector [3x1] (km)
%   v1Ini     - Actual initial velocity vector [3x1] (km/s)
%   r2         - Final position vector [3x1] (km)
%   v2Fin     - Actual final velocity vector [3x1] (km/s)
%   flightTime - Time of flight (s)
%   dm         - Direction of motion: 'S' short-way (< 180°), 'L' long-way (> 180°)
%   mu         - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   v1      - Transfer velocity at r1 [3x1] (km/s), NaN unless flag is 'ok'
%   v2      - Transfer velocity at r2 [3x1] (km/s), NaN unless flag is 'ok'
%   deltaV1 - Required ΔV at departure (km/s)
%   deltaV2 - Required ΔV at arrival (km/s)
%   deltaV  - Total ΔV = deltaV1 + deltaV2 (km/s)
%   flag    - Status string: 'ok' or error description
%   a       - Semi-major axis of the transfer orbit (km)  (NaN if invalid)
%   e       - Eccentricity of the transfer orbit (-)      (NaN if invalid)
%==========================================================================

    %------------------------------ Config ---------------------------------
    tol             = 1e-12;      % Relative tolerance on elliptic-domain boundary
    maxIter          = 100;       % Safety limit for iterations
    verifyFgTol    = 1e-2;      % Tolerance for f*gdot - fdot*g ≈ 1 check
    small            = 1e-12;     % Small number for zero-guards

    %--------------------------- Input checks ------------------------------
    if nargin < 7
        error('lambertGauss: Not enough input arguments.');
    end

    % Ensure column vectors
    if size(r1,2) > size(r1,1), r1 = r1.'; end
    if size(r2,2) > size(r2,1), r2 = r2.'; end
    if size(v1Ini,2) > size(v1Ini,1), v1Ini = v1Ini.'; end
    if size(v2Fin,2) > size(v2Fin,1), v2Fin = v2Fin.'; end

    if numel(r1)~=3 || numel(r2)~=3 || numel(v1Ini)~=3 || numel(v2Fin)~=3
        error('lambertGauss: r1, r2, v1Ini, v2Fin must be 3x1 vectors.');
    end
    if ~(isscalar(mu) && mu>0)
        error('lambertGauss: mu must be a positive scalar.');
    end
    if ~(isscalar(flightTime) && flightTime>0)
        error('lambertGauss: flightTime must be a positive scalar.');
    end
    if ~ischar(dm) || ~ismember(upper(dm), {'S','L'})
        error('lambertGauss: dm must be ''S'' (short-way) or ''L'' (long-way).');
    end
    dm = upper(dm);

    %-------------------------- Initialization -----------------------------
    v1 = NaN(3,1);
    v2 = NaN(3,1);
    deltaV1 = NaN; deltaV2 = NaN; deltaV = NaN;
    a = NaN; e = NaN;

    %----------------------- Geometric precompute ---------------------------
    magR1 = norm(r1);
    magR2 = norm(r2);
    cosDeltanu = max(-1, min(1, dot(r1, r2) / (magR1 * magR2)));

    % Choose sign of sinΔν by short/long way
    if dm == 'S'
        sinDeltanu =  sqrt(max(0, 1.0 - cosDeltanu^2));
    else
        sinDeltanu = -sqrt(max(0, 1.0 - cosDeltanu^2));
    end

    deltanu = mod(atan2(sinDeltanu, cosDeltanu), 2*pi);
    cosHalfDeltanu = cos(0.5*deltanu);
    if abs(cosHalfDeltanu) < 1e-12
        flag = 'Singular case: Δν ≈ 180° not supported by Gauss method';
        return;
    end

    sqrtR1r2 = sqrt(magR1*magR2);

    %------------------ Gauss parameters (l, m for elliptic) ----------------
    l = (magR1 + magR2)/(4*sqrtR1r2*cosHalfDeltanu) - 0.5;

    denomCubed = (2*sqrtR1r2*cosHalfDeltanu)^3;
    if abs(denomCubed) < small
        flag = 'Invalid geometry: Denominator near zero';
        return;
    end
    m = (mu * flightTime^2) / denomCubed;

    %---------------- Bracketed solve of the elliptic Gauss relation --------
    % y = 1 + x2(x1)*(l+x1) and m = y^2*(l+x1), with x1 = sin(dE/4)^2 in (0,1).
    % On the long way l and m are negative and so is y, the ratio between
    % sector and triangle. orientation makes both cases increase with x1.
    orientation = sign(cosHalfDeltanu);
    gaussResidual = @(x) orientation * ((l + x) * (1 + gaussX2(x)*(l + x))^2 - m);
    lowerBound = 0.0;
    upperBound = 1.0 - 1e-12;
    if gaussResidual(lowerBound) > tol * max(1.0, abs(m))
        flag = 'No elliptic solution in Gauss convergence domain';
        return;
    end
    if gaussResidual(upperBound) < 0
        flag = 'No elliptic solution bracket for Gauss equation';
        return;
    end
    for iter = 1:maxIter
        x1 = 0.5 * (lowerBound + upperBound);
        if x1 <= lowerBound || x1 >= upperBound, break; end
        if gaussResidual(x1) > 0
            upperBound = x1;
        else
            lowerBound = x1;
        end
    end
    y = 1 + gaussX2(x1)*(l + x1);

    %---------------------- Orbital parameters (p,a,e) ----------------------
    % From Gauss relations
    cosDeltaE2 = 1 - 2*x1;                         % cos(ΔE/2)
    sin2Term = max(0, 1.0 - cosDeltaE2^2);        % to avoid tiny negatives
    sindeltaE2 = sqrt(sin2Term);                   % dE/2 is in (0,pi)

    % Semi-latus rectum
    p = (y^2 * magR1^2 * magR2^2 * sinDeltanu^2) / (mu * flightTime^2);
    if ~(isfinite(p) && p>0)
        flag = 'Invalid transfer: p <= 0';
        return;
    end

    % Semi-major axis (elliptic)
    numA = magR1 + magR2 - 2*sqrtR1r2*cosHalfDeltanu*cosDeltaE2;
    denA = 2 * (sindeltaE2^2);
    if abs(denA) < small
        flag = 'Invalid transfer: Denominator for a near zero';
        return;
    end
    a = numA / denA;

    if ~(isfinite(a) && a>0)
        flag = 'Invalid transfer: a <= 0 (Non-elliptic or degenerate)';
        return;
    end

    e = sqrt(max(0, 1 - p/a));  % clamp for small negative round-off
    if ~(isfinite(e) && e>=0 && e<1)
        flag = 'Invalid transfer: Eccentricity not in [0,1)';
        return;
    end

    %--------------------- f, g and time-derivatives ------------------------
    f    = 1.0 - (magR2/p) * (1.0 - cosDeltanu);
    g    = (magR1*magR2*sinDeltanu) / sqrt(mu*p);
    if abs(g) < small
        flag = 'Singular case: g ≈ 0 (Cannot form velocities)';
        return;
    end

    tanHalfDeltanu = sin(0.5*deltanu) / cosHalfDeltanu;
    fdot = sqrt(mu/p) * tanHalfDeltanu * ((1.0 - cosDeltanu)/p - 1/magR2 - 1/magR1);
    gdot = 1.0 - (magR1/p) * (1.0 - cosDeltanu);

    % Consistency check f*gdot - fdot*g ≈ 1
    fgRel = f*gdot - fdot*g;
    if abs(fgRel - 1.0) > verifyFgTol
        flag = sprintf('f*gdot - fdot*g = %.6f (expected ≈ 1)', fgRel);
        return;
    end

    %---------------------- Transfer velocities v1, v2 ----------------------
    u1 = (r2 - f*r1) / g;
    u2 = (gdot*r2 - r1) / g;
    if ~arrivesAtTarget(r1, u1, r2, u2, flightTime, mu)
        flag = 'Solution does not reach r2';
        return;
    end
    v1 = u1;
    v2 = u2;
    flag = 'ok';

    %---------------------------- ΔV accounting -----------------------------
    deltaV1 = norm(v1Ini - v1);
    deltaV2 = norm(v2 - v2Fin);
    deltaV  = deltaV1 + deltaV2;
end

function x2 = gaussX2(x1)
% (dE - sin(dE)) / sin(dE/2)^3 as a function of x1 = sin(dE/4)^2. The closed
% form loses digits near zero, where the Gauss series converges fast.
    if x1 > 0.1
        half = 2 * asin(sqrt(x1));
        x2 = (2*half - sin(2*half)) / sin(half)^3;
        return;
    end
    term = 1.0;
    series = 1.0;
    for n = 1:40
        term = term * x1 * (2*n + 4) / (2*n + 3);
        series = series + term;
    end
    x2 = (4/3) * series;
end
