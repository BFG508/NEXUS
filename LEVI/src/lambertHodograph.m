function [v1dv, v2dv] = lambertHodograph(r1, r2, p, e, dnu, mu)
%==========================================================================
% lambertHodograph: Computes transfer velocities at r1 and r2 using the orbital
%                hodograph representation for a conic with given p and e.
%
% Inputs:
%   r1  - Initial position vector [3x1] (km)
%   r2  - Final position vector [3x1] (km)
%   p   - Semi-latus rectum of the transfer orbit (km)
%   e   - Eccentricity of the transfer orbit (-)
%   dnu - True-anomaly change from r1 to r2 (rad)
%   mu   - Gravitational parameter of the central body (km^3/s^2)
%
% Outputs:
%   v1dv - Transfer velocity at r1 [3x1] (km/s)
%   v2dv - Transfer velocity at r2 [3x1] (km/s)
%==========================================================================
    % Ensure column vectors
    if size(r1,2) > size(r1,1), r1 = r1.'; end
    if size(r2,2) > size(r2,1), r2 = r2.'; end

    r1mag = norm(r1);
    r2mag = norm(r2);

    if p <= 0
        error('lambertHodograph: p must be positive');
    end
    if e < 0
        error('lambertHodograph: e must be non-negative');
    end

    % Plane normal along the angular momentum. Past 180 degrees the motion
    % goes against the right-hand rule from r1 to r2.
    dnu = mod(dnu, 2*pi);
    h = cross(r1, r2);
    if norm(h) < 1e-9 * r1mag * r2mag
        error('lambertHodograph:undefinedPlane', ...
            'r1 and r2 are aligned, so they do not define the transfer plane.');
    end
    hhat = h / norm(h);
    if dnu > pi, hhat = -hhat; end

    % Radial and transverse unit vectors
    er1 = r1 / r1mag;
    er2 = r2 / r2mag;
    et1 = cross(hhat, er1);
    et2 = cross(hhat, er2);

    % The conic equation gives e*cos(nu) at both ends. Their angle sum gives
    % e*sin(nu) with its sign, and stays accurate close to the apsides.
    ecos1 = p/r1mag - 1;
    ecos2 = p/r2mag - 1;
    esin1 = (ecos1*cos(dnu) - ecos2) / sin(dnu);
    esin2 = (ecos1 - ecos2*cos(dnu)) / sin(dnu);
    if abs(hypot(ecos1, esin1) - e) > 1e-5 * max(1, e)
        error('lambertHodograph:inconsistentOrbit', ...
            'p, e and dnu do not describe one conic through r1 and r2.');
    end

    % Polar components and vectors
    vscale = sqrt(mu / p);
    v1dv = vscale * (esin1 * er1 + (1 + ecos1) * et1);
    v2dv = vscale * (esin2 * er2 + (1 + ecos2) * et2);
end
