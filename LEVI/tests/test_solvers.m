function tests = test_solvers
% Regression tests against independent references: numerical integration of the
% two-body problem, the gradient of the zonal potential and known orbits.
tests = functiontests(localfunctions);
end

function setupOnce(testCase)
project_dir = fileparts(fileparts(mfilename('fullpath')));
addpath(fullfile(project_dir, 'func'));
testCase.TestData.mu = 398600.4418;
end

function testKeplerMatchesNumericalIntegration(testCase)
mu = testCase.TestData.mu;
options = odeset('RelTol', 1e-12, 'AbsTol', 1e-10);
r0 = [7000; 0; 0];
for speed = [0.8, 1.05, 1.3, 1.5]
    v0 = speed * sqrt(mu/7000) * [0.1; 0.9; 0.4] / norm([0.1; 0.9; 0.4]);
    for time = [900, 14000, 40000, -25000]
        [~, y] = ode113(@(t, s) [s(4:6); -mu*s(1:3)/norm(s(1:3))^3], [0 time], [r0; v0], options);
        [r, v, status] = kepler(r0, v0, time, mu);
        verifyEqual(testCase, status, 'ok');
        verifyLessThan(testCase, norm(r - y(end,1:3)'), 1e-3);
        verifyLessThan(testCase, norm(v - y(end,4:6)'), 1e-6);
    end
end
end

function testStumpffFunctionsAreSmoothAroundTheSeries(testCase)
for psi = [-0.1, 0.1, -1e-6, 1e-6]
    [below2, below3] = findc2c3(psi * (1 - 1e-9));
    [above2, above3] = findc2c3(psi * (1 + 1e-9));
    verifyLessThan(testCase, abs(below2 - above2), 1e-10 * abs(psi) + 1e-14);
    verifyLessThan(testCase, abs(below3 - above3), 1e-10 * abs(psi) + 1e-14);
end
end

function testZonalTermsMatchThePotentialGradient(testCase)
mu = testCase.TestData.mu;
Re = 6378.137; J2 = 1.08263e-3; J3 = -2.5327e-6;
U2 = @(r) -mu*J2*Re^2/norm(r)^3 * (3*(r(3)/norm(r))^2 - 1)/2;
U3 = @(r) -mu*J3*Re^3/norm(r)^4 * (5*(r(3)/norm(r))^3 - 3*(r(3)/norm(r)))/2;
for r = [5000 7000 -3000; 3000 0 -2000; 4500 0 -6000]
    base = zonalEquationMotion([r; 0; 0; 0], J2, J3, Re, mu, false, false);
    with2 = zonalEquationMotion([r; 0; 0; 0], J2, J3, Re, mu, true, false);
    with3 = zonalEquationMotion([r; 0; 0; 0], J2, J3, Re, mu, false, true);
    g2 = gradient3(U2, r);
    g3 = gradient3(U3, r);
    verifyLessThan(testCase, norm(with2(4:6) - base(4:6) - g2), 1e-5 * norm(g2));
    verifyLessThan(testCase, norm(with3(4:6) - base(4:6) - g3), 1e-5 * norm(g3));
end
end

function testZeroRevolutionSolversRecoverKnownOrbits(testCase)
mu = testCase.TestData.mu;
r1 = [7000; 0; 0];
for speed = [0.9, 1.05, 1.25]
    v1 = speed * sqrt(mu/7000) * [0.05; 0.9; 0.4] / norm([0.05; 0.9; 0.4]);
    a = 1 / (2/7000 - norm(v1)^2/mu);
    period = 2*pi * sqrt(a^3/mu);
    for fraction = [0.05, 0.3, 0.7, 0.9]
        tof = fraction * period;
        [r2, v2] = kepler(r1, v1, tof, mu);
        dm = direction(r1, v1, r2);
        name = sprintf('speed %.2f, fraction %.2f, %s', speed, fraction, dm);
        [u1, u2, status] = lambertUniVar(r1, r2, v1, dm, 'L', 0, tof, [], mu);
        verifySolution(testCase, ['universal: ' name], status, u1, u2, v1, v2);
        [u1, u2, ~, ~, deltaV, status] = lambertGauss(r1, v1, r2, v2, tof, dm, mu);
        verifySolution(testCase, ['Gauss: ' name], status, u1, u2, v1, v2);
        verifyLessThan(testCase, deltaV, 1e-5);
        [u1, u2, status] = lambertb(r1, r2, v1, dm, 'L', 0, tof, mu);
        verifySolution(testCase, ['Battin: ' name], status, u1, u2, v1, v2);
    end
end
end

function testHyperbolicTransfers(testCase)
mu = testCase.TestData.mu;
r1 = [7000; 0; 0];
v1 = [1; 11.5; 2];
for tof = [300, 2000, 20000]
    [r2, v2] = kepler(r1, v1, tof, mu);
    [u1, u2, status] = lambertUniVar(r1, r2, v1, 'S', 'L', 0, tof, [], mu);
    verifySolution(testCase, 'universal', status, u1, u2, v1, v2);
    [u1, u2, status] = lambertb(r1, r2, v1, 'S', 'L', 0, tof, mu);
    verifySolution(testCase, 'Battin', status, u1, u2, v1, v2);
    [u1, ~, ~, ~, ~, status] = lambertGauss(r1, v1, r2, v2, tof, 'S', mu);
    verifyNotEqual(testCase, status, 'ok');
    verifyTrue(testCase, all(isnan(u1)));
end
end

function testMultiRevolutionBranches(testCase)
% One of the two branches must be the orbit that produced r2. The universal
% solver must return both, and Battin must agree with one of them or fail.
mu = testCase.TestData.mu;
r1 = [7000; 0; 0];
v1 = [0.5; 1.05*sqrt(mu/7000); 0.3];
a = 1 / (2/7000 - norm(v1)^2/mu);
period = 2*pi * sqrt(a^3/mu);
for turns = [1.3, 2.3, 1.7, 2.7]
    tof = turns * period;
    [r2, v2] = kepler(r1, v1, tof, mu);
    dm = direction(r1, v1, r2);
    nrev = floor(turns);
    [low1, low2, lowStatus] = lambertUniVar(r1, r2, v1, dm, 'L', nrev, tof, [], mu);
    [high1, high2, highStatus] = lambertUniVar(r1, r2, v1, dm, 'H', nrev, tof, [], mu);
    verifyEqual(testCase, lowStatus, 'ok');
    verifyEqual(testCase, highStatus, 'ok');
    verifyGreaterThan(testCase, norm(low1 - high1), 1e-4);
    verifyLessThan(testCase, min(norm([low1; low2] - [v1; v2]), norm([high1; high2] - [v1; v2])), 1e-6);
    verifyIntegratedArrival(testCase, r1, low1, r2, tof, mu);
    verifyIntegratedArrival(testCase, r1, high1, r2, tof, mu);
    for de = 'LH'
        [b1, b2, status] = lambertb(r1, r2, v1, dm, de, nrev, tof, mu);
        verifyEqual(testCase, status, 'ok', sprintf('Battin %s %.1f turns', de, turns));
        verifyLessThan(testCase, min(norm([b1; b2] - [low1; low2]), norm([b1; b2] - [high1; high2])), 1e-5);
    end
end
end

function testImpossibleRequestsNeverReportOk(testCase)
mu = testCase.TestData.mu;
r1 = [7000; 0; 0];
v1 = [0; sqrt(mu/7000); 0];
r2 = [0; 7000; 0];
for df = 'LH'
    [u, ~, status] = lambertUniVar(r1, r2, v1, 'S', df, 1, 1000, [], mu);
    verifyNotEqual(testCase, status, 'ok');
    verifyTrue(testCase, all(isnan(u)));
    [u, ~, status] = lambertb(r1, r2, v1, 'S', df, 1, 1000, mu);
    verifyNotEqual(testCase, status, 'ok');
    verifyTrue(testCase, all(isnan(u)));
end
for target = [-8000 8000; 0 0; 0 0]
    [~, ~, status] = lambertUniVar(r1, target, v1, 'S', 'L', 0, 3000, [], mu);
    verifyNotEqual(testCase, status, 'ok');
    [~, ~, status] = lambertb(r1, target, v1, 'S', 'L', 0, 3000, mu);
    verifyNotEqual(testCase, status, 'ok');
end
end

function testTransferCostFindsTheUnperturbedOrbit(testCase)
% Two points of one circular orbit need no manoeuvre when the time matches.
mu = testCase.TestData.mu;
r0 = [7000; 0; 0];
v0 = [0; sqrt(mu/7000); 0];
period = 2*pi * sqrt(7000^3/mu);
for turns = [0.6, 1.3]
    total = turns * period + 200;
    [rf, vf] = kepler(r0, v0, total, mu);
    [cost, nrev] = costDeltaV([100, total - 100], r0, v0, rf, vf, 7000, 7000, period, total, mu);
    verifyLessThan(testCase, cost, 1e-5);
    verifyEqual(testCase, nrev, floor(turns));
end
end

function g = gradient3(potential, r)
g = zeros(3,1);
h = 2;
for k = 1:3
    d = zeros(3,1); d(k) = h;
    g(k) = (8*(potential(r+d) - potential(r-d)) - (potential(r+2*d) - potential(r-2*d))) / (12*h);
end
end

function dm = direction(r1, v1, r2)
dm = 'S';
if dot(cross(r1, r2), cross(r1, v1)) < 0, dm = 'L'; end
end

function verifySolution(testCase, name, status, u1, u2, v1, v2)
verifyEqual(testCase, status, 'ok', name);
verifyLessThan(testCase, norm(u1 - v1), 1e-6, name);
verifyLessThan(testCase, norm(u2 - v2), 1e-6, name);
end

function verifyIntegratedArrival(testCase, r1, u1, r2, tof, mu)
options = odeset('RelTol', 1e-12, 'AbsTol', 1e-10);
[~, y] = ode113(@(t, s) [s(4:6); -mu*s(1:3)/norm(s(1:3))^3], [0 tof], [r1; u1], options);
verifyLessThan(testCase, norm(y(end,1:3)' - r2), 1e-2);
end
