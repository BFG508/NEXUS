function [r_f, v_f, errFlag] = kepler(r0, v0, t, mu)
%==========================================================================
% kepler: Universal-variable Keplerian propagator. Propagates an initial
%         state (r0,v0) by time t under two-body dynamics.
%
% Inputs:
%   r0 - Initial position vector [3xN] (km)
%   v0 - Initial velocity vector [3xN] (km/s)
%   t  - Propagation time (s) (scalar or [1xN])
%   mu - Gravitational parameter (km^3/s^2)
%
% Outputs:
%   r_f    - Final position vector [3xN] (km)
%   v_f    - Final velocity vector [3xN] (km/s)
%   errFlag- 'ok' or error description
%==========================================================================
    errFlag = 'ok';
    if nargin < 4
        errFlag = 'insufficient inputs';
        r_f = r0; v_f = v0; return;
    end

    if size(r0,1) ~= 3
        if size(r0,2) == 3, r0 = r0.'; else, error('r0 must be 3xN'); end
    end
    if size(v0,1) ~= 3
        if size(v0,2) == 3, v0 = v0.'; else, error('v0 must be 3xN'); end
    end
    
    N = size(r0, 2);
    if isscalar(t), t = repmat(t, 1, N); end
    
    r_f = r0; 
    v_f = v0;
    
    active_t = abs(t) >= 1e-12;
    if ~any(active_t)
        return;
    end

    r0m  = sqrt(sum(r0.^2, 1)); % vecnorm(r0, 2, 1) fallback for older versions
    v0m  = sqrt(sum(v0.^2, 1));
    rv0  = sum(r0 .* v0, 1);
    alpha = 2 ./ r0m - v0m.^2 ./ mu;

    % A closed orbit repeats, so only the fraction of a period matters.
    idx_ell = alpha > 0;
    period = 2*pi ./ sqrt(mu .* alpha(idx_ell).^3);
    t(idx_ell) = rem(t(idx_ell), period);

    chi = zeros(1, N);
    for k = 1:N
        if ~active_t(k) || t(k) == 0, continue; end
        [chi(k), converged] = solveChi(r0m(k), rv0(k), alpha(k), t(k), mu);
        if ~converged
            errFlag = 'Kepler propagation did not converge for some inputs';
        end
    end

    z = alpha .* chi.^2;
    [C, S] = findc2c3(z);

    f = 1 - (chi.^2 ./ r0m) .* C;
    g = t - (chi.^3 ./ sqrt(mu)) .* S;

    % Update only those where t is non-zero
    r_f(:, active_t) = f(active_t) .* r0(:, active_t) + g(active_t) .* v0(:, active_t);
    rfm = sqrt(sum(r_f.^2, 1));

    fdot = (sqrt(mu) ./ (rfm .* r0m)) .* (z.*S - 1) .* chi;
    gdot = 1 - (chi.^2 ./ rfm) .* C;

    v_f(:, active_t) = fdot(active_t) .* r0(:, active_t) + gdot(active_t) .* v0(:, active_t);

    % Consistency check
    check = abs(f .* gdot - fdot .* g - 1);
    if any(~(check(active_t) <= 1e-6))
        errFlag = 'f*gdot - fdot*g deviation detected';
    end
end

function [chi, converged] = solveChi(r0, rv0, alpha, t, mu)
% Newton iteration on Kepler's universal equation, kept inside a bracket.
% The equation increases with chi because its derivative is the radius.
    sqmu = sqrt(mu);
    direction = sign(t);
    target = sqmu * abs(t);
    sigma = direction * rv0 / sqmu;

    if alpha > 0
        upper = 2*pi / sqrt(alpha);
    else
        upper = sqmu * abs(t) / r0;
        for k = 1:200
            if keplerTime(upper, r0, sigma, alpha) >= target, break; end
            upper = 2 * upper;
        end
    end
    lower = 0;
    chi = min(max(target * max(alpha, 0), 0.01*upper), 0.99*upper);

    converged = false;
    for k = 1:200
        [value, slope] = keplerTime(chi, r0, sigma, alpha);
        if value > target, upper = chi; else, lower = chi; end
        next = chi - (value - target) / slope;
        if ~(next > lower && next < upper)
            next = 0.5 * (lower + upper);
        end
        step = abs(next - chi);
        chi = next;
        if step <= 4 * eps(chi)
            converged = true;
            break;
        end
    end
    % The bracket is at rounding level even if Newton still jitters.
    converged = converged || (upper - lower) <= 1e-12 * upper || step <= 1e-12 * chi;
    chi = direction * chi;
end

function [value, radius] = keplerTime(chi, r0, sigma, alpha)
    z = alpha * chi^2;
    [C, S] = findc2c3(z);
    value = chi^3*S + sigma*chi^2*C + r0*chi*(1 - z*S);
    radius = chi^2*C + sigma*chi*(1 - z*S) + r0*(1 - z*C);
end
