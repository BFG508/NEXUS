function [J, nrevBest] = costDeltaV(tvec, r0Base, v0IniBase, rBase, vFinBase, tMean, tf, mu)
%==========================================================================
% costDeltaV: Objective function that computes total delta-V for given
%             maneuver times, scanning a small range of revolution counts.
%
% Inputs:
%   tvec        - [t1, t2] (s)
%   r0Base     - Baseline initial position [3x1] (km)
%   v0IniBase - Baseline initial velocity [3x1] (km/s)
%   rBase      - Baseline final position   [3x1] (km)
%   vFinBase  - Baseline final velocity   [3x1] (km/s)
%   tMean     - Mean orbital period (s)
%   tf          - Total mission time (s)
%   mu          - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   J           - Objective value (total delta-V in km/s, or penalty)
%   nrevBest   - Best revolution count (>=0), or -1 if invalid
%==========================================================================

    % Extract times
    t1 = tvec(1);
    t2 = tvec(2);

    % Penalties
    highPenalty   = 1e5;
    mediumPenalty = 1e3;

    % Basic feasibility
    if t2 <= t1 || t1 < 0 || t2 > tf
        J = highPenalty; nrevBest = -1; return;
    end

    tof = t2 - t1;
    if tof <= 0
        J = highPenalty; nrevBest = -1; return;
    end

    % Propagate to maneuver epochs (Keplerian)
    try
        [r0New, v0New, ~] = kepler(r0Base, v0IniBase, t1,  mu);
        [rNew,  vNew,  ~] = kepler(rBase,   vFinBase,  -(tf - t2), mu);
    catch
        J = highPenalty; nrevBest = -1; return;
    end

    % Estimated revolution window from tof
    nEst = tof / tMean;
    nMin = max(0, floor(nEst - 0.5));
    nMax = ceil(nEst + 0.5);
    nMax = min(nMax, 5);  % cap for efficiency

    % Scan short/long way per revolution count
    dvBest   = inf;
    nrevBest = -1;

    for nrev = nMin:nMax
        try
            % Both directions, and both branches when there are revolutions
            branches = 'L';
            if nrev > 0, branches = 'LH'; end
            for dm = 'SL'
                for df = branches
                    [v0T, vT, status] = lambertUniVar( ...
                        r0New, rNew, v0New, dm, df, nrev, tof, mu);
                    if ~strcmp(status, 'ok'), continue; end
                    dv = norm(v0T - v0New) + norm(vNew - vT);
                    if dv > 0 && dv < dvBest
                        dvBest   = dv;
                        nrevBest = nrev;
                    end
                end
            end
        catch
            % Skip on any solver error
            continue;
        end
    end

    % Final objective
    if isfinite(dvBest) && dvBest > 0
        J = dvBest;
    else
        J = mediumPenalty;
        nrevBest = -1;
    end
end
