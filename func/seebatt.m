function seebatt_val = seebatt(v)
%==========================================================================
% seebatt: Battin's auxiliary continued fraction for zero revolutions.
%
% Inputs:
%   v - Non-dimensional input, greater than -1
%
% Outputs:
%   seebatt_val - Auxiliary function value
%==========================================================================
    levels = 200;
    sqrt1pv = sqrt(1.0 + v);
    eta     = v / (1.0 + sqrt1pv)^2;

    tail = 1.0;
    for n = levels:-1:4
        tail = 1.0 + n^2/(4*n^2 - 1) * eta / tail;
    end
    seebatt_val = 8.0 * (1.0 + sqrt1pv) / ...
                  (3.0 + 1.0 / (5.0 + eta + (9.0/7.0) * eta / tail));
end
