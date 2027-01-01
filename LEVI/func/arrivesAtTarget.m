function ok = arrivesAtTarget(r1, v1, r2, v2, tof, mu)
%==========================================================================
% arrivesAtTarget: Propagates a Lambert solution and checks that it reaches
%                  the requested end state.
%
% Inputs:
%   r1, v1 - Departure position (km) and velocity (km/s) [3x1]
%   r2, v2 - Arrival   position (km) and velocity (km/s) [3x1]
%   tof    - Time of flight (s)
%   mu     - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   ok     - true when position and velocity agree within 1e-6, relative to
%            the largest radius and the largest speed
%==========================================================================
    tolerance = 1e-6;
    ok = false;
    if ~isreal(v1) || ~isreal(v2) || any(~isfinite([v1; v2])), return; end
    [r, v, status] = kepler(r1, v1, tof, mu);
    ok = strcmp(status, 'ok') ...
        && norm(r - r2) <= tolerance * max(norm(r1), norm(r2)) ...
        && norm(v - v2) <= tolerance * max(norm(v1), norm(v2));
end
