function [c2, c3] = findc2c3(psi)
%==========================================================================
% findc2c3: Computes the Stumpff functions C(psi) and S(psi) used in the
%           universal-variable formulation.
%
% Inputs:
%   psi - Universal variable parameter (non-dimensional), scalar or array
%
% Outputs:
%   c2  - Stumpff C(psi), same size as psi
%   c3  - Stumpff S(psi), same size as psi
%==========================================================================
    c2 = zeros(size(psi));
    c3 = zeros(size(psi));

    % The closed forms subtract nearly equal numbers close to zero, so the
    % series covers |psi| <= 0.1. Its first omitted term is below 1e-22.
    seriesLimit = 0.1;

    idx_ell = psi > seriesLimit;
    if any(idx_ell, 'all')
        p_ell = psi(idx_ell);
        spsi = sqrt(p_ell);
        c2(idx_ell) = 2 * sin(spsi/2).^2 ./ p_ell;
        c3(idx_ell) = (spsi - sin(spsi)) ./ (spsi.^3);
    end

    idx_hyp = psi < -seriesLimit;
    if any(idx_hyp, 'all')
        p_hyp = -psi(idx_hyp);
        spsi = sqrt(p_hyp);
        c2(idx_hyp) = 2 * sinh(spsi/2).^2 ./ p_hyp;
        c3(idx_hyp) = (sinh(spsi) - spsi) ./ (spsi.^3);
    end

    idx_par = abs(psi) <= seriesLimit;
    if any(idx_par, 'all')
        p_par = psi(idx_par);
        term2 = ones(size(p_par)) / 2;
        term3 = ones(size(p_par)) / 6;
        c2_par = term2;
        c3_par = term3;
        for k = 1:9
            term2 = -term2 .* p_par / ((2*k + 1) * (2*k + 2));
            term3 = -term3 .* p_par / ((2*k + 2) * (2*k + 3));
            c2_par = c2_par + term2;
            c3_par = c3_par + term3;
        end
        c2(idx_par) = c2_par;
        c3(idx_par) = c3_par;
    end
end
