function [v1dv, v2dv, error, flag, loops] = lambertUniVar(r1, r2, v1, dm, df, nrev, tof, tbi, mu)
%==========================================================================
% lambertUniVar: Solves Lambert's problem using the universal-variable
%                formulation. Supports multi-revolution solutions and
%                low-/high-energy branches.
%
% Inputs:
%   r1   - Initial position vector ijk [3x1] (km)
%   r2   - Final   position vector ijk [3x1] (km)
%   v1   - Initial velocity vector ijk [3x1] (km/s)  (kept for compatibility, not used)
%   dm   - Direction of motion: 'S' = short (< 180°), 'L' = long (> 180°)
%   df   - Flight branch for nrev >= 1: 'L' = psi above the minimum-time value,
%          'H' = psi below it. Ignored when nrev = 0.
%   nrev - Number of revolutions: 0,1,2,... (integer)
%   tof  - Time of flight (s)
%   tbi  - Kept for compatibility, not used. May be [].
%   mu   - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   v1dv  - Transfer velocity at r1 [3x1] (km/s), NaN unless error is 'ok'
%   v2dv  - Transfer velocity at r2 [3x1] (km/s), NaN unless error is 'ok'
%   error - 'ok', or the reason why there is no verified solution
%   flag  - 'ok' when the solution reaches r2, otherwise the same reason
%   loops - Number of iterations performed
%==========================================================================

    if nargin < 9
        builtin('error', 'Not enough input arguments.');
    end
    loops = 0;
    v1dv = NaN(3,1);
    v2dv = NaN(3,1);

    r1 = r1(:); r2 = r2(:);
    if numel(r1) ~= 3 || numel(r2) ~= 3 || numel(v1) ~= 3
        builtin('error', 'Vectors r1, r2, and v1 must have 3 elements.');
    end
    dm = upper(char(dm));
    df = upper(char(df));
    if ~ismember(dm, {'S','L'}) || ~ismember(df, {'L','H'})
        builtin('error', 'dm must be ''S'' or ''L'' and df must be ''L'' or ''H''.');
    end
    if ~isscalar(tof) || ~isfinite(tof) || tof <= 0 || ~isscalar(mu) || mu <= 0
        builtin('error', 'tof and mu must be positive scalars.');
    end
    if ~isscalar(nrev) || nrev < 0 || floor(nrev) ~= nrev
        builtin('error', 'nrev must be a non-negative integer.');
    end

    %------------------------------ Geometry -------------------------------
    magr1 = norm(r1);
    magr2 = norm(r2);
    cosDeltaNu = max(-1, min(1, dot(r1, r2) / (magr1 * magr2)));

    % norm(r1/|r1| + r2/|r2|) = 2*cos(dnu/2) stays accurate near 180 degrees
    A = sqrt(magr1 * magr2 / 2) * norm(r1/magr1 + r2/magr2);
    if dm == 'L', A = -A; end

    if abs(A) <= 1e-6 * sqrt(magr1 * magr2)
        error = 'Impossible 180° singular transfer';
        flag = error;
        return;
    end
    if norm(cross(r1, r2)) <= 1e-12 * magr1 * magr2 && cosDeltaNu > 0
        error = 'Transfer plane is not defined: r1 and r2 are aligned';
        flag = error;
        return;
    end

    %------------------------- Bracket for psi -----------------------------
    % flightTime grows with psi for nrev = 0. For nrev >= 1 it falls to a
    % minimum and then grows again.
    increasing = true;
    if nrev == 0
        psiLow = -4 * pi^2;
        psiHigh = 4 * pi^2;
        while flightTime(psiLow, A, magr1, magr2, mu) > tof
            psiHigh = psiLow;
            psiLow = 2 * psiLow;
            if psiLow < -4e5
                error = 'Time of flight is too short';
                flag = error;
                return;
            end
        end
    else
        psiLow = (2 * pi * nrev)^2;
        psiHigh = (2 * pi * (nrev + 1))^2;
        [psiMin, tofMin] = minimumTime(psiLow, psiHigh, A, magr1, magr2, mu);
        if tof < tofMin
            error = 'Time of flight is below the minimum for this number of revolutions';
            flag = error;
            return;
        end
        if df == 'H'
            psiHigh = psiMin;
            increasing = false;
        else
            psiLow = psiMin;
        end
    end

    %-------------- Newton iteration kept inside the bracket ---------------
    psi = 0.5 * (psiLow + psiHigh);
    converged = false;
    while loops < 200
        loops = loops + 1;
        [t, slope, y] = flightTime(psi, A, magr1, magr2, mu);
        if y > 0 && abs(t - tof) <= 1e-13 * tof
            converged = true;
            break;
        end
        if (t < tof) == increasing, psiLow = psi; else, psiHigh = psi; end
        next = psi - (t - tof) / slope;
        if ~(next > psiLow && next < psiHigh)
            next = 0.5 * (psiLow + psiHigh);
        end
        if abs(next - psi) <= 2 * eps(psi) || next == psiLow || next == psiHigh
            converged = y > 0;
            break;
        end
        psi = next;
    end
    if ~converged
        error = 'g did not converge';
        flag = error;
        return;
    end

    %------------------------------ Velocities -----------------------------
    f    = 1.0 - y / magr1;
    gdot = 1.0 - y / magr2;
    g    = A * sqrt(y / mu);
    u1 = (r2 - f*r1) / g;
    u2 = (gdot*r2 - r1) / g;
    if ~arrivesAtTarget(r1, u1, r2, u2, tof, mu)
        error = 'Solution does not reach r2';
        flag = error;
        return;
    end
    v1dv = u1;
    v2dv = u2;
    error = 'ok';
    flag = 'ok';
end

function [t, slope, y] = flightTime(psi, A, r1, r2, mu)
% Time of flight and its derivative with respect to psi. A negative y has no
% physical orbit and lies below the zero-time limit, so it counts as zero.
    [c2, c3] = findc2c3(psi);
    y = r1 + r2 + A * (psi*c3 - 1) / sqrt(c2);
    if ~(y > 0)
        t = 0;
        slope = NaN;
        return;
    end
    x = sqrt(y / c2);
    t = (x^3*c3 + A*sqrt(y)) / sqrt(mu);
    if abs(psi) > 0.1
        c2dot = (1 - psi*c3 - 2*c2) / (2*psi);
        c3dot = (c2 - 3*c3) / (2*psi);
    else
        c2dot = -1/24 + psi/360 - psi^2/13440 + psi^3/907200;
        c3dot = -1/120 + psi/2520 - psi^2/120960 + psi^3/9979200;
    end
    slope = (x^3 * (c3dot - 1.5*c3*c2dot/c2) ...
        + 0.125*A * (3*c3*sqrt(y)/c2 + A/x)) / sqrt(mu);
end

function [psi, t] = minimumTime(psiLow, psiHigh, A, r1, r2, mu)
% The slope changes sign once inside a revolution interval.
    for k = 1:200
        psi = 0.5 * (psiLow + psiHigh);
        if psi <= psiLow || psi >= psiHigh, break; end
        [~, slope] = flightTime(psi, A, r1, r2, mu);
        if slope < 0, psiLow = psi; else, psiHigh = psi; end
    end
    t = flightTime(psi, A, r1, r2, mu);
end
