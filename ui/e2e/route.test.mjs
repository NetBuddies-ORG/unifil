import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/route.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { formatRoute, HOME_ROUTE, parseRoute, resolveFloor, sameRoute } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`,
);

test('round-trips every canonical screen route without a fragment', () => {
  const routes = [
    { screen: 'home', section: 'projects' },
    { screen: 'home', section: 'templates' },
    { screen: 'home', section: 'trash' },
    { screen: 'home', section: 'learn' },
    { screen: 'home', section: 'rgie' },
    { screen: 'home', section: 'settings' },
    { screen: 'home', section: 'about' },
    { screen: 'project', step: 'project' },
    { screen: 'project', step: 'installation', view: 'schema' },
    { screen: 'project', step: 'installation', view: 'list' },
    { screen: 'project', step: 'installation', view: 'board' },
    { screen: 'project', step: 'plan', floor: null },
    { screen: 'project', step: 'plan', floor: 0 },
    { screen: 'project', step: 'plan', floor: 42 },
    { screen: 'project', step: 'dossier' },
  ];
  for (const r of routes) {
    const address = formatRoute(r);
    assert.ok(address.startsWith('/'), `expected path prefix for ${address}`);
    assert.ok(!address.includes('#'), `expected no fragment in ${address}`);
    const parsed = parseRoute(address);
    assert.equal(sameRoute(parsed, r), true, `round-trip failed for ${address}: ${JSON.stringify(parsed)}`);
  }
});

test('legacy hash routes migrate, unknown and malformed addresses fall back to home', () => {
  assert.deepEqual(parseRoute('#/plan?niveau=3'), { screen: 'project', step: 'plan', floor: 3 });
  const bad = [
    '',
    '#',
    '#/',
    '/accueil',
    '/accueil/projets',
    '/accueil/inconnu',
    '/projet/123',
    '/projet/../../../etc/passwd',
    '/installation/inconnu',
    '/plan/sous-page',
    '/dossier/export',
    '/<script>alert(1)</script>',
    '/' + 'a'.repeat(400),
  ];
  for (const address of bad) {
    assert.deepEqual(parseRoute(address), HOME_ROUTE, `failed fallback for ${address}`);
  }
});

test('plan route ignores invalid niveau parameter safely', () => {
  assert.deepEqual(parseRoute('/plan?niveau=-1'), { screen: 'project', step: 'plan', floor: null });
  assert.deepEqual(parseRoute('/plan?niveau=abc'), { screen: 'project', step: 'plan', floor: null });
  assert.deepEqual(parseRoute('/plan?niveau=1.5'), { screen: 'project', step: 'plan', floor: null });
  assert.deepEqual(parseRoute('/plan?niveau=1234567890123'), { screen: 'project', step: 'plan', floor: null });
  assert.deepEqual(parseRoute('/plan?niveau=3&extra=1'), { screen: 'project', step: 'plan', floor: 3 });
  assert.deepEqual(parseRoute('/PLAN/?niveau=0'), { screen: 'project', step: 'plan', floor: 0 });
});

test('resolveFloor keeps an existing floor or falls back to the first one', () => {
  const floors = [{ id: 10 }, { id: 20 }];
  assert.equal(resolveFloor(20, floors), 20);
  assert.equal(resolveFloor(99, floors), 10);
  assert.equal(resolveFloor(null, floors), 10);
  assert.equal(resolveFloor(10, []), null);
});
