function [r, v] = elementsToState(a, e, inc, raan, argp, nu, mu)
%==========================================================================
% elementsToState: Position and velocity of a closed orbit from its classical
%                  elements, in the inertial frame of the angles.
%
% Inputs:
%   a    - Semimajor axis (km), above 0
%   e    - Eccentricity, from 0 to below 1
%   inc  - Inclination (rad)
%   raan - Right ascension of the ascending node (rad)
%   argp - Argument of periapsis (rad)
%   nu   - True anomaly (rad)
%   mu   - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   r    - Position [3x1] (km)
%   v    - Velocity [3x1] (km/s)
%==========================================================================
    if ~(a > 0) || ~(e >= 0 && e < 1) || ~(mu > 0)
        error('LEVI:elements', 'The orbit must be closed: a > 0, 0 <= e < 1 and mu > 0.');
    end
    p = a * (1 - e^2);
    position = p / (1 + e*cos(nu)) * [cos(nu); sin(nu); 0];
    velocity = sqrt(mu/p) * [-sin(nu); e + cos(nu); 0];

    aboutZ = @(x) [cos(x) -sin(x) 0; sin(x) cos(x) 0; 0 0 1];
    aboutX = @(x) [1 0 0; 0 cos(x) -sin(x); 0 sin(x) cos(x)];
    rotation = aboutZ(raan) * aboutX(inc) * aboutZ(argp);
    r = rotation * position;
    v = rotation * velocity;
end
