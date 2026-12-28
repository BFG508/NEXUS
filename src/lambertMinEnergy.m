function [v0, aMin, eMin, tMin] = lambertMinEnergy(r0, r, mu)
%==========================================================================
% lambertMinEnergy: Minimum-energy Lambert transfer between two position vectors.
%              Computes the initial velocity, minimum semi-major axis,
%              minimum eccentricity, and minimum time of flight for the
%              classical (two-body) minimum-energy solution.
%
% Inputs:
%   r0  - Initial position vector [3xN] (km)
%   r   - Final   position vector [3xN] (km)
%   mu  - Gravitational parameter of the central body (km^3/s^2)
%
% Outputs:
%   v0    - Initial velocity vector for the minimum-energy transfer [3xN] (km/s)
%   aMin - Minimum semi-major axis [1xN] (km)
%   eMin - Minimum eccentricity [1xN] (-)
%   tMin - Minimum time of flight [1xN] (s)
%==========================================================================

    if size(r0,1) ~= 3
        if size(r0,2) == 3, r0 = r0.'; else, error('lambertMinEnergy:badInput', 'r0 must be 3xN'); end
    end
    if size(r,1) ~= 3
        if size(r,2) == 3, r  = r.';  else, error('lambertMinEnergy:badInput', 'r must be 3xN');  end
    end

    N = size(r0, 2);
    if size(r, 2) ~= N
        error('lambertMinEnergy:badInput', 'r0 and r must have the same number of columns');
    end

    if ~isfinite(mu) || mu <= 0
        error('lambertMinEnergy:badMu', 'Gravitational parameter mu must be positive and finite.');
    end

    % Magnitudes
    r0Mag = sqrt(sum(r0.^2, 1));
    rMag  = sqrt(sum(r.^2, 1));

    if any(r0Mag < 1e-12 | rMag < 1e-12)
        error('lambertMinEnergy:zeroRadius', 'Position magnitudes must be non-zero.');
    end

    % Geometry
    cosDnu = sum(r0 .* r, 1) ./ (r0Mag .* rMag);
    cosDnu = max(-1, min(1, cosDnu)); % clamp
    dnu     = acos(cosDnu);

    if any(abs(sin(dnu)) < 1e-12)
        error('lambertMinEnergy:singularity', 'Transfer angle too close to 0 or pi; minimum-energy velocity undefined.');
    end

    % Chord and semiperimeter
    c = sqrt(r0Mag.^2 + rMag.^2 - 2.*r0Mag.*rMag.*cosDnu);
    if any(c < 1e-12)
        error('lambertMinEnergy:degenerateChord', 'Chord length is ~0; geometry is degenerate.');
    end
    s = (r0Mag + rMag + c) / 2;

    % Minimum-energy orbital parameters
    aMin = s / 2;
    pMin = (r0Mag .* rMag ./ c) .* (1 - cosDnu);

    % Eccentricity (clip for numerical safety)
    e2 = 1 - 2.*pMin ./ s;
    e2(e2 < 0 & e2 > -1e-12) = 0;
    if any(e2 < 0)
        error('lambertMinEnergy:complexEcc', 'Computed eccentricity would be complex (check geometry/units).');
    end
    eMin = sqrt(e2);

    % Minimum time of flight (alpha = pi)
    sinBetaE = sqrt(max(0, (s - c) ./ s));
    betaE     = 2 * asin(sinBetaE);
    alphaE    = pi;
    tMin      = sqrt(aMin.^3 / mu) .* (alphaE - (betaE - sin(betaE)));

    % Initial velocity
    denom = r0Mag .* rMag .* sin(dnu);
    if any(abs(denom) < 1e-12)
        error('lambertMinEnergy:singularity', 'Transfer angle leads to zero denominator in velocity calculation.');
    end

    term1  = sqrt(mu .* pMin) ./ denom;
    factor = 1 - (rMag ./ pMin) .* (1 - cosDnu);

    % Compute v0 vectorized
    v0 = bsxfun(@times, term1, r - bsxfun(@times, factor, r0));
end
