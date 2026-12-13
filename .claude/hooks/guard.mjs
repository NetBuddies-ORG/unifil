#!/usr/bin/env node
// guard.mjs: PreToolUse hook. Blocks, before they run, the tool calls CLAUDE.md forbids: acting on an
// environment (deploy, promote, cluster, provider), writing production paths, reading or writing secret
// files and developer credentials, disabling the guardrails themselves, and running downloaded code.
// Exit code 2 refuses the call and shows the reason to Claude.
// Source: netbuddies-org/quebuche (.claude/hooks/guard.mjs). Only the block below changes from one
// repository to another; the rest is identical everywhere (NetBuddies-ORG/ai-playbook).
// Test: node --test .claude/hooks/guard.test.mjs
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';

// ── À adapter au projet ───────────────────────────────────────────────────────────────────────
// Dossiers dont le contenu se déploie tout seul (GitOps) : toute modification y est refusée. Fragments
// de regex, `/` échappé. Vide ici : rien ne se déploie depuis ce dépôt sans un humain.
const PROD_DIRS = [];
// Fichiers secrets, en plus des `.env*`, `*.env*`, `*.tfvars` et `*.tfstate*`, toujours bloqués
// (`*.example` reste autorisé) : noms exacts, motifs de nom, et dossiers dont le contenu est secret.
const SECRET_NAMES = ['secrets.json'];
// Certificats de signature de code et clé privée de mise à jour (Tauri).
const SECRET_PATTERNS = [/\.pem$/, /\.p12$/, /\.pfx$/, /\.key$/];
const SECRET_DIRS = [];
// Variables qui sautent un hook Git et qu'un agent ne doit pas définir.
const HOOK_BYPASS_VARS = ['HUSKY', 'SKIP'];
// Commandes du projet qui publient : [fragment de commande (regex), raison, drapeaux].
// Un fragment est cherché en position de commande, après `VAR=valeur`, `env`, `sudo` ou un préfixe de chemin.
const PROJECT_RULES = [
  [String.raw`cargo\s+publish\b`, 'la publication sur crates.io est un acte humain'],
  [String.raw`(pnpm|npm|yarn)(\s+-{1,2}[\w-]+(=\S+)?)*\s+publish\b`, 'la publication sur npm est un acte humain'],
  [String.raw`wasm-pack\s+publish\b`, 'la publication sur npm est un acte humain'],
];
// ─────────────────────────────────────────────────────────────────────────────────────────────

const input = JSON.parse(readFileSync(0, 'utf8') || '{}');
const tool = input.tool_name ?? '';
const args = input.tool_input ?? {};
const root = process.env.CLAUDE_PROJECT_DIR ?? input.cwd ?? process.cwd();

const PROD = `(${PROD_DIRS.join('|')})`;
const PROD_PATHS = PROD_DIRS.length ? new RegExp(String.raw`(^|\/)${PROD}(\/|$)`) : null;
const PROD_IN_COMMAND = PROD_DIRS.length ? new RegExp(String.raw`(^|[\s'"=\/])${PROD}(\/|$|[\s'";|&)])`) : null;

// Developer credentials outside the repository (OWASP ASI03): never read by an agent, wherever the path starts.
const HOME = String.raw`(~|\$HOME|\$\{HOME\}|\/root|\/home\/[\w.-]+|\/Users\/[\w.-]+)`;
const CREDENTIAL_PATHS = new RegExp(String.raw`(^|[\s'"=~\/])(\.ssh\/|\.aws\/|\.azure\/|\.gnupg\/|\.kube\/|\.config\/(gh|doppler|gcloud)\/|\.docker\/config\.json|\.netrc\b|\.git-credentials\b|\.git\/git-crypt\/|id_(rsa|ecdsa|ed25519)\b)|${HOME}\/(\.(npmrc|yarnrc\.yml|pypirc)\b|\.expo\/|\.nuget\/NuGet\/NuGet\.Config\b)`);
// The guardrails themselves (OWASP ASI10): no write from a shell command; the Edit tool asks (settings.json).
const GUARDRAIL_PATHS = /(^|[\s'"=\/])(\.claude(?!\/work\b)(\/|(?=[\s'";|&)]|$))|settings\.local\.json\b|\.git\/(hooks\/|config\b)|\.githooks\/)|~\/\.claude\b/;

const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const isExample = (name) => /\.example$/.test(name);
// Always secret, by name alone.
const isSecretName = (name) => !isExample(name) && (
  /^\.env(\.[\w-]+)*$/.test(name)
  || /\.tfvars$/.test(name)
  || /\.tfstate(\.[\w-]+)*$/.test(name)
  || SECRET_NAMES.includes(name));
// Secret by pattern (`backup.env`, `*.pem`) or by directory (`secrets/`). In a command these only count for
// an existing path, so `process.env`, `o.key` or a URL ending in `/secrets/actions` is not taken for a secret.
const NAME_PATTERNS = [/^[\w.-]+\.env$/, ...SECRET_PATTERNS];
const matchesPattern = (name) => !isExample(name) && NAME_PATTERNS.some((re) => re.test(name));
const inSecretDir = (p) => SECRET_DIRS.length > 0 && p.split('/').slice(0, -1).some((segment) => SECRET_DIRS.includes(segment));
const isSecretPath = (p) => {
  const name = path.posix.basename(p);
  return isSecretName(name) || matchesPattern(name) || inSecretDir(p);
};

// A command in command position: start of a line, after ; & | ( $( or a backtick, inside `sh -c "…"` or
// `eval "…"`, or after sudo/xargs/exec/nohup/time (with their options). Then any `VAR=value`, `env`, and
// a path prefix (`/usr/local/bin/kubectl`).
const at = (cmd, flags = '') => new RegExp(
  String.raw`(?:^|[;&|(\x60\n{!]\s*|\$\(\s*|\s-\w*c\s+['"]\s*|\beval\s+['"]?\s*|\b(?:then|do|else)\s+|\b(?:sudo|env|xargs|exec|command|nohup|time|nice|stdbuf|watch|parallel|timeout(?:\s+-\S+)*\s+\S+)(?:\s+-\S+(?:\s+[^-\s'"]\S*)?)*\s+['"]?\s*)`
  + String.raw`(?:\w+=\S*\s+)*(?:env(?:\s+-\S+)*\s+(?:\w+=\S*\s+)*)?(?:[\w.~-]*\/)*` + cmd, flags);
// git and gh with their global options: `git -C <dir> -c k=v push`, `gh -R org/repo workflow run`.
const GIT = String.raw`git(?:\s+(?:-C|-c|--git-dir|--work-tree|--namespace|--exec-path)\s+\S+|\s+-{1,2}[\w-]+(?:=\S+)?)*\s+`;
// Options before the subcommand: `helm -n prod upgrade`, `terraform -chdir=infra apply`.
const OPTS = String.raw`(?:\s+-{1,2}[\w-]+(?:=\S+)?(?:\s+[^-\s;&|]\S*)?)*\s+`;
const GH = String.raw`gh(?:\s+(?:-R|--repo)\s+\S+)*\s+`;
const NPX = String.raw`(?:npx(?:\s+-\S+)*\s+)?`;

const COMMAND_RULES = [
  [at(String.raw`kubectl\s+\S`), 'kubectl agit sur un cluster'],
  [at(String.raw`helm` + OPTS + String.raw`(install|upgrade|uninstall|delete|rollback)\b`), 'helm install/upgrade/uninstall/rollback agit sur un cluster (helm lint et template restent autorisés)'],
  [at(String.raw`(terraform|tofu)` + OPTS + String.raw`(apply|destroy|import|taint|untaint|state\s+(rm|mv|push))\b`), 'terraform modifie une infrastructure réelle'],
  [at(String.raw`argocd\s+\S`), 'argocd agit sur les déploiements'],
  [at(String.raw`doppler\s+\S`), 'doppler gère les secrets des environnements'],
  [at(String.raw`((ssh|scp|sftp)\s+\S|rsync\s+[^;&|\n]*\S:)`), 'aucun accès aux serveurs'],
  // (ssh vers le VPS du porteur est traité plus bas : lecture seule, exception unique.)
  [at(String.raw`docker\s+push\b`), 'la publication des images est un acte humain'],
  [at(NPX + String.raw`eas(-cli)?(@\S+)?\s+(submit|update)\b`), 'la publication mobile est un acte humain'],
  [at(GH + String.raw`workflow\s+run\b[^;&|\n]*(promote|release|rollback|stage|deploy)`, 'i'), 'promotion, release, rollback et déploiement sont des actes humains'],
  [at(GH + String.raw`workflow\s+run\s+(\d+\b|[^;&|\n]*--json\b)`), 'un workflow lancé par identifiant ou avec des entrées JSON ne peut pas être contrôlé : acte humain'],
  [at(GH + String.raw`release\s+(create|edit|delete|upload)\b`), 'la publication des releases est un acte humain'],
  [at(GH + String.raw`api\b(?=[^;&|\n]*((-X\s*|--method[\s=]+)(POST|PUT|PATCH|DELETE)\b|\s(-f|-F|--field|--raw-field|--input)\b))[^;&|\n]*(dispatches|releases|git\/refs|merges|\/merge\b)`, 'i'), 'écrire des releases, des références, des fusions ou des dispatches avec gh api est un acte humain'],
  [at(GH + String.raw`api\s+graphql\b[^;&|]*\bmutation\b`), 'les mutations GraphQL avec gh api sont un acte humain'],
  [at(GH + String.raw`auth\s+(token\b|status\b[^;&|\n]*(--show-token|\s-t\b))`), 'un agent ne lit pas le jeton GitHub'],
  [at(GIT + String.raw`tag\s+(-a|-s|-f|-d|-m|--annotate|--sign|--force|--delete|[^-\s])`), 'un tag peut déclencher une publication : créer ou supprimer un tag est interdit'],
  [at(GIT + String.raw`push\b[^;&|\n]*(\s--tags\b|\s--follow-tags\b|\s--force|\s-f\b|\s--delete\b|\s-d\b|\s--mirror\b|\s\+|\s:\S|\sv\d|refs\/tags\/)`), 'pousser des tags, forcer un push ou faire un push destructif est interdit'],
  [at(GIT + String.raw`update-ref\b[^;&|\n]*refs\/tags\/`), 'créer une référence de tag est interdit'],
  [at(GIT + String.raw`(commit|push)\b[^;&|\n]*\s--no-verify\b`), 'les hooks Git ne se contournent pas'],
  [at(GIT + String.raw`commit(?:\s+-{1,2}[\w-]+)*\s+-\w*n\w*(?=\s|$)`), 'les hooks Git ne se contournent pas'],
  // Pointing Git hooks elsewhere than `.githooks`, or unsetting them; reading the value stays allowed.
  [new RegExp(GIT.replace(/\\s\+$/, '') + String.raw`[^;&|\n]*(core\.hooksPath(=|\s+)(?!\.githooks\b)[^\s;&|-]|--unset(-all)?\s+core\.hooksPath\b)`), 'les hooks Git ne se contournent pas'],
  [at(GIT + String.raw`credential\s+(fill|get)\b`), 'un agent ne lit pas les identifiants Git enregistrés'],
  [at(String.raw`dotnet\s+user-secrets\s+(list|get)\b`), 'un agent ne lit pas les secrets utilisateur'],
  [at(String.raw`git-crypt\s+(export-key|unlock|lock|add-gpg-user)\b`), 'un agent ne manipule pas les clés git-crypt'],
  // Code downloaded and executed in one step (OWASP ASI05). A pipe into an interpreter that runs a script of
  // its own (`| python3 -m json.tool`, `| node -e …`, `| jq`) stays allowed.
  [/\b(curl|wget)\b[^;&\n]*\|\s*(sudo(\s+-\S+)*\s+)?(env\s+)?(\/\S*\/)?((ba|z|da)?sh(\s+-[a-z]+)*(\s+-s\b[^;&|\n]*)?|(python3?|node|perl|ruby)(\s+-s\b[^;&|\n]*|\s+-(?=\s|$)[^;&|\n]*)?)\s*(?=$|[;&|\n)])/, 'code téléchargé exécuté directement'],
  [/\b((ba|z|da)?sh|python3?|node|perl|ruby|source|\.)\s+(-\S+\s+)*<\(\s*(curl|wget)\b/, 'code téléchargé exécuté directement'],
  [/(\s-\w*c\s+|\beval\s+)["']?(\$\(|\x60)\s*(curl|wget)\b/, 'code téléchargé exécuté directement'],
  ...PROJECT_RULES.map(([fragment, reason, flags]) => [at(fragment, flags), reason]),
];
if (HOOK_BYPASS_VARS.length) {
  COMMAND_RULES.push([new RegExp(String.raw`(^|[\s;&|(\n])(${HOOK_BYPASS_VARS.map(escape).join('|')})=`), 'variable de contournement des hooks Git']);
}

const WRITE_VERB = /\bsed\s+-[a-zA-Z]*i|\btee\b|>|\bmv\b|\bcp\b|\brm\b|\binstall\b|\bdd\b|\sof=|\s(-o|--output)\s|\byq\b[^;&|]*\s-i|\bperl\s+-[a-zA-Z]*i|\btruncate\b|\bln\b|\bchmod\b|\bgit\s+(checkout|restore|rm|mv|apply|stash)\b|\b(python3?|node|ruby|perl)\b[^;&|\n]*(write|open\([^)]*['"][wax+]|unlink|remove|rmSync|rmdir|copyFile|rename|chmod|truncate|spawn|exec)/;
// Redirections that write nothing to a file.
const HARMLESS_REDIRECTS = /&?\d?>&\d|&?\d?>\s*\/dev\/null/g;

const block = (reason) => {
  process.stderr.write(`Bloqué par .claude/hooks/guard.mjs : ${reason}. Voir CLAUDE.md (« Ni déploiement ni publication », « Fichiers sensibles »). Ne contourne pas : explique à l'utilisateur et laisse-lui l'action.\n`);
  process.exit(2);
};

// Exception unique (demandée par le porteur, 22 novembre 2026) : LECTURE SEULE sur son VPS.
// Une seule commande `ssh`, vers ce serveur et cet utilisateur, dont la commande distante est une suite de
// lectures listées ci-dessous, séparées par `;`. Pas d'autre cible, pas de chaîne, pas d'écriture ni de sudo.
const VPS_READ_ONLY = /^ssh\s+root@100\.115\.97\.42\s+'([^']*)'$/;
// Les redirections `2>/dev/null` et `2>&1` ne servent qu'à taire les erreurs : elles sont retirées avant l'examen.
const VPS_HARMLESS = / ?2>\/dev\/null| ?2>&1/g;
const VPS_READS = [
  /^hostnamectl$/,
  /^uptime$/,
  /^df -h \/$/,
  /^ss -tlnp$/,
  /^systemctl list-units --type=service --state=running --no-pager$/,
  /^ls -la \/srv \/var\/www$/,
  /^ls -la \/srv$/,
  /^caddy version$/,
  /^nginx -v$/,
  /^ufw status verbose$/,
  /^cat \/etc\/caddy\/Caddyfile$/,
];
const isVpsReadOnly = (cmd) => {
  const m = VPS_READ_ONLY.exec(cmd.trim());
  if (!m) return false;
  const inner = m[1].replace(VPS_HARMLESS, '');
  if (/[$`|&<>\\]/.test(inner)) return false;
  return inner.split(';').every((part) => VPS_READS.some((re) => re.test(part.trim())));
};

// Écart par rapport au gabarit : l'outil PowerShell (shell principal sous Windows) passe par les mêmes règles.
if (tool === 'Bash' || tool === 'PowerShell') {
  const cmd = String(args.command ?? '');
  const vpsRead = isVpsReadOnly(cmd);
  for (const [re, reason] of COMMAND_RULES) {
    if (vpsRead && reason === 'aucun accès aux serveurs') continue;
    if (re.test(cmd)) block(reason);
  }
  const writes = WRITE_VERB.test(cmd.replace(HARMLESS_REDIRECTS, ''));
  if (PROD_IN_COMMAND?.test(cmd.replace(/\.\//g, '')) && writes) block('écriture dans un chemin de production');
  if (GUARDRAIL_PATHS.test(cmd) && writes) block('les garde-fous (réglages, hooks, hooks Git) ne se modifient pas depuis une commande shell');
  if (CREDENTIAL_PATHS.test(cmd)) block('identifiants du développeur (SSH, cloud, GitHub, Docker, Kubernetes, registres de paquets)');
  // Every word that looks like a path; `git show HEAD:app/.env.local` gives `app/.env.local`.
  for (const word of cmd.split(/[\s'"=<>|;&()`]+/)) {
    const token = word.replace(/^[^:\s]*:(?=[^/])/, '').replace(/^\.\//, '');
    if (!token) continue;
    const name = path.posix.basename(token);
    const exists = () => existsSync(path.resolve(root, token));
    if (isSecretName(name) || ((matchesPattern(name) || inSecretDir(token)) && exists())) block(`fichier sensible ${token}`);
  }
} else {
  const target = args.file_path ?? args.notebook_path ?? args.path;
  if (target) {
    const rel = path.relative(root, path.resolve(root, String(target))).split(path.sep).join('/');
    if (isSecretPath(rel)) block(`fichier sensible ${rel}`);
    if (CREDENTIAL_PATHS.test(String(target)) || CREDENTIAL_PATHS.test(rel)) block(`identifiants du développeur ${target}`);
    if (['Edit', 'Write', 'MultiEdit', 'NotebookEdit'].includes(tool)) {
      if (PROD_PATHS?.test(rel)) block(`chemin de production ${rel}`);
      if (/(^|\/)\.git\/(hooks\/|config$)/.test(rel)) block(`hooks et configuration Git ${rel}`);
    }
  }
}
process.exit(0);
