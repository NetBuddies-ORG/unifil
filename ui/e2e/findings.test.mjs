import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/findings.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { articleOf, countFindings, fieldOf, findingText, fixChange, groupChanges, solutionKey, sortFindings, stepOf, targetOf } = await import(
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

test('what blocks comes first, and a finding keeps its key when it comes back', () => {
  const warn = finding('mixed_breaker_advice', { circuit: 2, severity: 'warning' }), a = finding('breaker_too_high', { circuit: 1 }), b = finding('missing_number');
  const before = sortFindings([warn, a, a, b]);
  assert.deepEqual(before.map((x) => x.finding.code), ['breaker_too_high', 'breaker_too_high', 'missing_number', 'mixed_breaker_advice']);
  assert.equal(new Set(before.map((x) => x.key)).size, 4);
  assert.equal(sortFindings([warn, b]).at(-1).key, before.at(-1).key);
});

test('a finding points at what it is about', () => {
  assert.deepEqual(targetOf(finding('breaker_too_high', { circuit: 3 })), { t: 'circuit', id: 3 });
  assert.deepEqual(targetOf({ ...finding('earth_too_many_sockets'), differential: 4 }), { t: 'differential', id: 4 });
  assert.deepEqual(targetOf(finding('earth_above_30_ohm')), { t: 'earth', id: 0 });
  assert.equal(targetOf(finding('one_lighting_circuit')), null);
  assert.equal(fieldOf(finding('breaker_too_high', { circuit: 3 })), 'breaker');
  assert.equal(fieldOf(finding('too_many_sockets', { circuit: 3 })), null);
});

test('the sentence drops the circuit it stands beside, in both languages, and nothing else', () => {
  const say = (text) => () => text;
  const f = finding('breaker_too_high', { circuit: 1 });
  assert.equal(findingText(f, 'B', say('Circuit B : disjoncteur 20 A trop fort.')), 'Disjoncteur 20 A trop fort.');
  assert.equal(findingText(f, 'B', say('Kring B: automaat van 20 A te groot.')), 'Automaat van 20 A te groot.');
  assert.equal(findingText(f, 'B', say('Prise de terre : 42 Ω.')), 'Prise de terre : 42 Ω.');
  assert.equal(findingText({ ...finding('earth_above_30_ohm'), value: 425 }, '', (_, p) => p.value), '42,5');
});

test('a fix says the old value and the new one', () => {
  const doc = { circuits: [{ id: 1, breaker_a: 25, section_x10: 15 }] }, mm = (x) => `${x / 10} mm²`;
  assert.deepEqual(fixChange({ type: 'set_breaker', circuit: 1, amps: 16 }, doc, mm), { from: '25 A', to: '16 A' });
  assert.deepEqual(fixChange({ type: 'set_section', circuit: 1, section_x10: 25 }, doc, mm), { from: '1.5 mm²', to: '2.5 mm²' });
  assert.equal(fixChange({ type: 'set_in_conduit', circuit: 1, on: true }, doc, mm), null);
});

test('the grouped fix lists only the values it changes', () => {
  const doc = { circuits: [{ id: 1, breaker_a: 20, section_x10: 15 }, { id: 2, breaker_a: 32, section_x10: 15 }] };
  const fixes = [{ circuit: 1, breaker_a: 20, section_x10: 25 }, { circuit: 2, breaker_a: 20, section_x10: 25 }];
  assert.deepEqual(groupChanges(fixes, doc, (x) => String(x)), [
    { circuit: 1, from: '15', to: '25' }, { circuit: 2, from: '32 A', to: '20 A' }, { circuit: 2, from: '15', to: '25' },
  ]);
});
