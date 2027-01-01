function tests = testDesign
% Tests of the functions that help to design a transfer: minimum energy,
% hodograph, revolution times and the search of the departure and arrival.
tests = functiontests(localfunctions);
end

function setupOnce(testCase)
projectDir = fileparts(fileparts(mfilename('fullpath')));
addpath(fullfile(projectDir, 'src'));
testCase.TestData.mu = 398600.4418;
end

function testMinimumEnergyMatchesTheUniversalSolver(testCase)
mu = testCase.TestData.mu;
r1 = [15945.34; 0; 0];
r2 = [12214.83899; 10249.46731; 0];
[v, a, e, t] = lambertMinEnergy(r1, r2, mu);
[u, ~, status] = lambertUniVar(r1, r2, zeros(3,1), 'S', 'L', 0, t, mu);
verifyEqual(testCase, status, 'ok');
verifyLessThan(testCase, norm(u - v), 1e-9);
% The semi-major axis is a quarter of the perimeter of the triangle.
perimeter = norm(r1) + norm(r2) + norm(r2 - r1);
verifyEqual(testCase, a, perimeter/4, 'RelTol', 1e-14);
verifyEqual(testCase, norm(v)^2/2 - mu/norm(r1), -mu/(2*a), 'RelTol', 1e-12);
eccentricity = cross(v, cross(r1, v))/mu - r1/norm(r1);
verifyEqual(testCase, norm(eccentricity), e, 'AbsTol', 1e-12);
% Any other time of flight needs more energy at the departure.
for other = [0.7, 0.9, 1.1, 1.5] * t
    u = lambertUniVar(r1, r2, zeros(3,1), 'S', 'L', 0, other, mu);
    verifyGreaterThan(testCase, norm(u), norm(v));
end
end

function testMinimumEnergyRejectsAlignedPositions(testCase)
mu = testCase.TestData.mu;
verifyError(testCase, @() lambertMinEnergy([7000;0;0], [-9000;0;0], mu), 'lambertMinEnergy:singularity');
verifyError(testCase, @() lambertMinEnergy([7000;0;0], [9000;0;0], mu), 'lambertMinEnergy:singularity');
end

function testHodographRecoversKnownVelocities(testCase)
mu = testCase.TestData.mu;
r1 = [7000; 0; 0];
for speed = [0.9, 1.1, 1.5]
    v1 = speed * sqrt(mu/7000) * [0.1; 0.9; 0.4] / norm([0.1; 0.9; 0.4]);
    for time = [600, 2500, 4000]
        [r2, v2] = kepler(r1, v1, time, mu);
        h = cross(r1, v1);
        p = norm(h)^2 / mu;
        e = norm(cross(v1, h)/mu - r1/norm(r1));
        dnu = mod(atan2(dot(cross(r1, r2), h)/norm(h), dot(r1, r2)), 2*pi);
        [u1, u2] = lambertHodograph(r1, r2, p, e, dnu, mu);
        verifyLessThan(testCase, norm(u1 - v1), 1e-8);
        verifyLessThan(testCase, norm(u2 - v2), 1e-8);
    end
end
verifyError(testCase, @() lambertHodograph(r1, [0;8000;0], 7000, 0.9, pi/2, mu), ...
    'lambertHodograph:inconsistentOrbit');
verifyError(testCase, @() lambertHodograph(r1, [-8000;0;0], 7000, 0.1, pi, mu), ...
    'lambertHodograph:undefinedPlane');
end

function testRevolutionTimesUseTheMeanOrbit(testCase)
mu = testCase.TestData.mu;
times = computeTBI(3, 7000, 10000, mu);
period = 2*pi*sqrt(8500^3/mu);
verifyEqual(testCase, times(:,1), ((3:2:7)' * pi).^2, 'RelTol', 1e-14);
verifyEqual(testCase, times(:,2), [1.5; 2.5; 3.5] * period, 'RelTol', 1e-14);
verifyError(testCase, @() computeTBI(0, 7000, 10000, mu), 'computeTBI:badNmax');
verifyError(testCase, @() computeTBI(1.5, 7000, 10000, mu), 'computeTBI:badNmax');
verifyError(testCase, @() computeTBI(1, -7000, 10000, mu), 'computeTBI:badA');
verifyError(testCase, @() computeTBI(1, 7000, 10000, 0), 'computeTBI:badMu');
end

function testTimingSearchComesCloseToHohmann(testCase)
mu = testCase.TestData.mu;
a0 = 7000;
af = 10000;
coast = 900;
total = 5200;
half = pi * sqrt(((a0 + af)/2)^3 / mu);
n0 = sqrt(mu/a0^3);
nf = sqrt(mu/af^3);
% The target is where a Hohmann transfer that leaves after the coast arrives.
angle = n0*coast + pi + nf*(total - coast - half);
r0 = [a0; 0; 0];
v0 = [0; sqrt(mu/a0); 0];
rf = af * [cos(angle); sin(angle); 0];
vf = sqrt(mu/af) * [-sin(angle); cos(angle); 0];
hohmann = sqrt(mu/a0)*(sqrt(2*af/(a0+af)) - 1) + sqrt(mu/af)*(1 - sqrt(2*a0/(a0+af)));
guesses = [700 4500; 1000 4300; 4000 100];
results = optimizationSimplex(r0, rf, v0, vf, a0, af, total, guesses, 2*half, mu);
verifySize(testCase, results, [2 4]);
verifyTrue(testCase, issorted(results(:,3)));
verifyGreaterThan(testCase, results(1,3), hohmann * (1 - 1e-9));
verifyLessThan(testCase, results(1,3), hohmann * 1.01);
verifyEqual(testCase, costDeltaV(results(1,1:2), r0, v0, rf, vf, 2*half, total, mu), ...
    results(1,3), 'RelTol', 1e-12);
verifyError(testCase, @() optimizationSimplex(r0, rf, v0, vf, a0, af, total, [1 2 3], 2*half, mu), '');
end
