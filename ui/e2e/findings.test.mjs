import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/findings.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { articleOf, countFindings, solutionKey, stepOf } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`,
);

const finding = (code, { circuit = null, severity = 'error', reference = '' } = {}) => ({ code, circuit, severity, reference, verified: true, differential: null, value: 0, limit: 0 });

test('a finding belongs to the step where it is fixed', () => {
  assert.equal(stepOf(finding('missing_address')), 'project');
  assert.equal(stepOf(finding('missing_vat', { severity: 'warning' })), 'project');
  assert.equal(stepOf(finding('points_to_place')), 'plan');
  assert.equal(stepOf(finding('bathroom_board_in_volume')), 'plan');
  assert.equal(stepOf(finding('too_many_sockets', { circuit: 1 })), 'installation');
});

test('a missing protective conductor is a matter of the circuit, not of the title block', () => {
  const f = finding('missing_protective_conductor', { circuit: 1, reference: '5.4.3.6' });
  assert.equal(stepOf(f), 'installation');
  assert.equal(solutionKey(f), 'finding.missing_protective_conductor.fix');
  const ref = { url: 'rgie.pdf', pdf_page_offset: 0, rules: [{ code: 'title_block', reference: '3.1.2.1 a', page: 61 }, { code: f.code, reference: '5.4.3.6', page: 181 }] };
  assert.equal(articleOf(f, ref).page, 181);
});

test('what is only to check is counted apart', () => {
  assert.deepEqual(countFindings([finding('missing_address'), finding('missing_vat', { severity: 'warning' })]), { toFix: 1, toCheck: 1 });
  assert.deepEqual(countFindings([]), { toFix: 0, toCheck: 0 });
});
