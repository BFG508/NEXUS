function kbatt_val = kbatt(v)
%==========================================================================
% kbatt: Battin's continued fraction K(v) for the cubic in his Lambert method.
%
% Inputs:
%   v - Non-dimensional input
%
% Outputs:
%   kbatt_val - Value of K(v)
%==========================================================================
    levels = 200;
    tail = 1.0;
    for i = levels:-1:1
        n = floor(i/2);
        if mod(i, 2) == 1
            d = 2*(3*n + 2)*(6*n + 1) / (9*(4*n + 1)*(4*n + 3));
        else
            d = 2*(3*n + 1)*(6*n - 1) / (9*(4*n - 1)*(4*n + 1));
        end
        tail = 1.0 + d * v / tail;
    end
    kbatt_val = (1/3) / tail;
end
