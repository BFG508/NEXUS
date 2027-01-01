function tests = testCode
% The MATLAB code analyzer must have nothing to say about the project.
tests = functiontests(localfunctions);
end

function testTheAnalyzerFindsNoIssues(testCase)
% Each release of the analyzer has its own rules. The code follows the ones of R2024a.
assumeEqual(testCase, version('-release'), '2024a');
project = fileparts(fileparts(mfilename('fullpath')));
found = codeIssues(fullfile(project, {'src', 'tests', 'examples'}));
for k = 1:height(found.Issues)
    issue = found.Issues(k,:);
    verifyFail(testCase, sprintf('%s:%d %s', issue.Location, issue.LineStart, issue.Description));
end
end
