// The version guard of tools/release-candidate.sh (ADR 0387 item 11). The tag
// v0.1.0-rc.44 went to a commit with the version rc.43, because a stopped run
// had changed Cargo.toml and had made no commit. The test runs the script on a
// temporary repository with a local origin. The commands gh and cargo are
// stubs, so nothing goes to a different computer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
// The candidates up to rc.9 need no notes file and no fit walk line.
const OLD = '0.1.0-rc.1';
const NEW = '0.1.0-rc.2';
const cargoToml = (version) => `[workspace.package]\nversion = "${version}"\n`;

function setup(t) {
  const dir = mkdtempSync(join(tmpdir(), 'release-candidate-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const origin = join(dir, 'origin.git');
  const work = join(dir, 'work');
  const bin = join(dir, 'bin');
  mkdirSync(join(work, 'tools'), { recursive: true });
  mkdirSync(bin);
  for (const name of ['release-candidate.sh', 'check-fit-walk.sh', 'release_desktop.py']) {
    cpSync(join(root, 'tools', name), join(work, 'tools', name));
  }
  const stub = (name, body) => {
    writeFileSync(join(bin, name), `#!/bin/sh\n${body}\n`);
    chmodSync(join(bin, name), 0o755);
  };
  stub('cargo', 'exit 0');
  stub('gh', 'case "$1" in api) echo \'{"workflow_runs":[{"status":"completed","conclusion":"success","html_url":"-"}]}\' ;; esac');
  const env = {
    ...process.env,
    PATH: `${bin}:${process.env.PATH}`,
    GIT_CONFIG_GLOBAL: join(dir, 'gitconfig'),
    GIT_CONFIG_NOSYSTEM: '1',
  };
  writeFileSync(env.GIT_CONFIG_GLOBAL, [
    '[user]', 'name = Test', 'email = test@example.invalid',
    '[commit]', 'gpgsign = false',
    `[url "${origin}"]`, 'insteadOf = git@github.com:example/studio.git', '',
  ].join('\n'));
  const git = (...args) => execFileSync('git', args, { cwd: work, env, encoding: 'utf8' }).trim();
  execFileSync('git', ['init', '--quiet', '--bare', origin], { env });
  git('init', '--quiet', '--initial-branch=main');
  git('remote', 'add', 'origin', 'git@github.com:example/studio.git');
  writeFileSync(join(work, 'Cargo.toml'), cargoToml(OLD));
  writeFileSync(join(work, 'Cargo.lock'), '');
  git('add', '.');
  git('commit', '--quiet', '-m', 'Start');
  git('push', '--quiet', 'origin', 'main');
  const run = () => spawnSync('bash', ['tools/release-candidate.sh', NEW, '--yes', '--no-deploy'], { cwd: work, env, encoding: 'utf8' });
  return { work, git, run };
}

test('the tag goes to a commit with the version of the candidate', (t) => {
  const { git, run } = setup(t);
  const result = run();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const tagged = git('ls-remote', 'origin', `refs/tags/v${NEW}`).split('\t')[0];
  assert.match(tagged, /^[0-9a-f]{40}$/, 'the script must push the tag');
  assert.equal(git('show', `${tagged}:Cargo.toml`), cargoToml(NEW).trim(),
    'ADR 0387 item 11: the tag must agree with Cargo.toml of its commit. Fix the version step in tools/release-candidate.sh.');
});

test('a version that is not committed stops the script before a push', (t) => {
  const { work, git, run } = setup(t);
  const before = git('ls-remote', 'origin');
  writeFileSync(join(work, 'Cargo.toml'), cargoToml(NEW));
  const result = run();
  assert.notEqual(result.status, 0, 'ADR 0387 item 11: tools/release-candidate.sh must stop when Cargo.toml has a change that is not committed.');
  assert.match(result.stderr, /Cargo\.toml or Cargo\.lock has changes that are not committed/);
  assert.equal(git('ls-remote', 'origin'), before, 'ADR 0387 item 11: the script must push nothing.');
  assert.equal(readFileSync(join(work, 'Cargo.toml'), 'utf8'), cargoToml(NEW), 'the script must keep the change of the user');
});

test('a lock file that is not committed stops the script, also when the commit has the version', (t) => {
  const { work, git, run } = setup(t);
  writeFileSync(join(work, 'Cargo.toml'), cargoToml(NEW));
  git('commit', '--quiet', '-m', 'Set the version', '--', 'Cargo.toml');
  const before = git('ls-remote', 'origin');
  writeFileSync(join(work, 'Cargo.lock'), 'changed\n');
  const result = run();
  assert.notEqual(result.status, 0, 'ADR 0387 item 11: tools/release-candidate.sh must stop when Cargo.lock has a change that is not committed.');
  assert.match(result.stderr, /Cargo\.toml or Cargo\.lock has changes that are not committed/);
  assert.equal(git('ls-remote', 'origin'), before, 'ADR 0387 item 11: the script must push nothing.');
});


test('fit walk diagnostics give the current decision and correction', () => {
  const result = spawnSync('bash', [join(root, 'tools/check-fit-walk.sh'), '0.1.0-rc.999999'], { encoding: 'utf8' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /ADR 0376 §The Fit Check Before A Candidate/);
  assert.match(result.stderr, /page walk of ADR 0376 item 146/);
  assert.match(result.stderr, /full sheet walk of item 154/);
  const walk = readFileSync(join(root, 'tools/drive-ui.mjs'), 'utf8');
  assert.match(walk, /ADR 0376 item 146: the page "\$\{entry.name\}" did not open/);
});
