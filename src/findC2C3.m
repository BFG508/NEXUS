function [c2, c3] = findC2C3(psi)
%==========================================================================
% findC2C3: Computes the Stumpff functions C(psi) and S(psi) used in the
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

    idxEll = psi > seriesLimit;
    if any(idxEll, 'all')
        pEll = psi(idxEll);
        spsi = sqrt(pEll);
        c2(idxEll) = 2 * sin(spsi/2).^2 ./ pEll;
        c3(idxEll) = (spsi - sin(spsi)) ./ (spsi.^3);
    end

    idxHyp = psi < -seriesLimit;
    if any(idxHyp, 'all')
        pHyp = -psi(idxHyp);
        spsi = sqrt(pHyp);
        c2(idxHyp) = 2 * sinh(spsi/2).^2 ./ pHyp;
        c3(idxHyp) = (sinh(spsi) - spsi) ./ (spsi.^3);
    end

    idxPar = abs(psi) <= seriesLimit;
    if any(idxPar, 'all')
        pPar = psi(idxPar);
        term2 = ones(size(pPar)) / 2;
        term3 = ones(size(pPar)) / 6;
        c2Par = term2;
        c3Par = term3;
        for k = 1:9
            term2 = -term2 .* pPar / ((2*k + 1) * (2*k + 2));
            term3 = -term3 .* pPar / ((2*k + 2) * (2*k + 3));
            c2Par = c2Par + term2;
            c3Par = c3Par + term3;
        end
        c2(idxPar) = c2Par;
        c3(idxPar) = c3Par;
    end
end
