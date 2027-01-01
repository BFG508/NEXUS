function optimResults = optimizationSimplex(r0Base, rBase, v0IniBase, vFinBase, a0, af, tf, initialGuesses, tMean, mu)
%==========================================================================
% optimizationSimplex: Nelder–Mead (simplex) timing optimization to
%   minimize total delta-V for a two-burn Lambert transfer. Scans multiple
%   initial guesses and considers different revolution counts.
%
% Inputs:
%   r0Base         - Baseline initial position [3x1] (km)
%   rBase          - Baseline final position   [3x1] (km)
%   v0IniBase     - Baseline initial velocity [3x1] (km/s)
%   vFinBase      - Baseline final velocity   [3x1] (km/s)
%   a0              - Initial semi-major axis (km)
%   af              - Final   semi-major axis (km)
%   tf              - Total mission time (s)
%   initialGuesses - Matrix of initial guesses [N x 2] (s): [t1, t2]
%   tMean          - Mean orbital period (s)
%   mu              - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   optimResults - [M x 4] valid solutions:
%                   [ t1 (s), t2 (s), total delta-V (km/s), optimal nrev ]
%==========================================================================

    %---------------------------- Input checks -----------------------------
    if nargin < 10
        error('optimizationSimplex: Not enough input arguments');
    end
    if numel(r0Base)~=3 || numel(rBase)~=3 || numel(v0IniBase)~=3 || numel(vFinBase)~=3
        error('Position and velocity vectors must have 3 elements');
    end
    if size(initialGuesses,2) ~= 2
        error('initialGuesses must be an N x 2 matrix [t1, t2]');
    end
    if a0 <= 0 || af <= 0 || tf <= 0 || tMean <= 0 || mu <= 0
        error('Physical parameters must be positive');
    end

    % Ensure column vectors
    if size(r0Base,2) > size(r0Base,1), r0Base = r0Base.'; end
    if size(rBase,   2) > size(rBase,   1), rBase    = rBase.';    end
    if size(v0IniBase,2)>size(v0IniBase,1), v0IniBase = v0IniBase.'; end
    if size(vFinBase, 2)>size(vFinBase,  1), vFinBase  = vFinBase.';  end

    %------------------------- Optimization options ------------------------
    maxFunEvals = 1e4;
    tolX          = 1e-6;
    tolFun        = 1e-6;
    penaltyMedium = 1e3;

    % Objective function (returns [J, nrevBest])
    funObj = @(tvec) costDeltaV(tvec, r0Base, v0IniBase, rBase, ...
                                 vFinBase, tMean, tf, mu);

    %---------------------------- Diagnostics ------------------------------
    fprintf('=== SIMPLEX OPTIMIZATION STARTED ===\n');
    fprintf('Initial guesses: %d\n', size(initialGuesses,1));
    fprintf('Total mission time:     %.2f s (%.2f min)\n', tf, tf/60);
    fprintf('Mean orbital period:    %.2f s (%.2f min)\n', tMean, tMean/60);
    fprintf('Tolerances: TolX = %.0e, TolFun = %.0e\n', tolX, tolFun);
    fprintf('====================================\n\n');

    %------------------------------- Loop ----------------------------------
    nGuesses = size(initialGuesses, 1);
    optimResults = NaN(nGuesses, 4);

    for i = 1:nGuesses
        fprintf('Processing initial guess %d/%d: [%.1f, %.1f] s\n', ...
                i, nGuesses, initialGuesses(i,1), initialGuesses(i,2));

        x0 = initialGuesses(i, :);

        % Quick validity check for the guess
        if x0(2) <= x0(1) || x0(1) < 0 || x0(2) > tf
            fprintf('  Skipped: the times must be in order, between 0 and %.1f s\n\n', tf);
            continue;
        end

        options = optimset('MaxFunEvals', maxFunEvals, ...
                           'TolX', tolX, ...
                           'TolFun', tolFun, ...
                           'Display', 'off', ...
                           'MaxIter', 500);

        try
            [xOpt, fval] = fminsearch(@(t) funObj(t), x0, options);

            % Re-evaluate to retrieve best nrev
            [~, nrevCheck] = funObj(xOpt);

            % Validation criteria
            valid = fval > 0 && fval < penaltyMedium && ...
                    xOpt(2) > xOpt(1) && xOpt(1) > 0 && xOpt(2) < tf && ...
                    nrevCheck >= 0;

            if valid
                optimResults(i, :) = [xOpt(1), xOpt(2), fval, nrevCheck];
                fprintf('  ✓ Valid solution:\n');
                fprintf('    t1 = %.2f s, t2 = %.2f s\n', xOpt(1), xOpt(2));
                fprintf('    Delta-V = %.4f km/s, nrev = %d\n\n', fval, nrevCheck);
            else
                fprintf('  ✗ Rejected by validation\n');
                if fval >= penaltyMedium
                    fprintf('    Reason: Non-convergence (fval = %.0e)\n', fval);
                elseif xOpt(2) <= xOpt(1)
                    fprintf('    Reason: Times not ordered\n');
                elseif xOpt(1) <= 0 || xOpt(2) >= tf
                    fprintf('    Reason: Times out of bounds\n');
                elseif nrevCheck < 0
                    fprintf('    Reason: Invalid revolution count\n');
                end
                fprintf('\n');
            end

        catch ME
            fprintf('  ✗ Optimization error: %s\n\n', ME.message);
        end
    end

    %----------------------------- Results ---------------------------------
    optimResults = optimResults(~isnan(optimResults(:,3)), :);
    if isempty(optimResults)
        warning('optimizationSimplex: No valid solutions found');
        fprintf('SUGGESTIONS:\n');
        fprintf('- Check initial guesses\n');
        fprintf('- Relax optimization tolerances\n');
        fprintf('- Revisit orbital parameters\n');
        return;
    end

    % Sort by total delta-V ascending
    [~, idx] = sort(optimResults(:,3));
    optimResults = optimResults(idx, :);

    fprintf('=== OPTIMIZATION RESULTS ===\n');
    fprintf('Valid solutions: %d\n', size(optimResults,1));
    fprintf('Best solution:\n');
    fprintf('  t1 = %.2f s (%.2f min)\n', optimResults(1,1), optimResults(1,1)/60);
    fprintf('  t2 = %.2f s (%.2f min)\n', optimResults(1,2), optimResults(1,2)/60);
    fprintf('  Transfer time = %.2f s (%.2f min)\n', ...
            optimResults(1,2)-optimResults(1,1), (optimResults(1,2)-optimResults(1,1))/60);
    fprintf('  Total delta-V = %.4f km/s\n', optimResults(1,3));
    fprintf('  Revolutions   = %d\n', optimResults(1,4));

    if size(optimResults,1) > 1
        fprintf('\nDelta-V range: %.4f – %.4f km/s\n', ...
                min(optimResults(:,3)), max(optimResults(:,3)));
        fprintf('Improvement vs. worst: %.2f%%\n', ...
                100*(max(optimResults(:,3)) - min(optimResults(:,3)))/max(optimResults(:,3)));
    end
    fprintf('=============================\n');
end
