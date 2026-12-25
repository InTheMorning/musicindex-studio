import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOST_STEPS, S3_PROVIDERS, s3ProviderFields, sftpLoginOptions } from '../ui/hoststeps.js';

test('only the desktop offers ssh-agent login', () => {
  assert.deepEqual(sftpLoginOptions(true), [['key', 'Private key'], ['password', 'Password']]);
  assert.deepEqual(sftpLoginOptions(false), [
    ['key', 'Private key'], ['password', 'Password'], ['agent', 'ssh-agent'],
  ]);
});

test('each setup has steps, source pages and a check date', () => {
  assert.deepEqual(Object.keys(HOST_STEPS), ['sftp', 'nsite', 'manual']);
  assert.deepEqual(Object.values(S3_PROVIDERS).map(({ name }) => name),
    ['Cloudflare R2', 'Amazon S3', 'Other S3 provider']);
  for (const { steps, sources, checked } of [...Object.values(HOST_STEPS), ...Object.values(S3_PROVIDERS)]) {
    assert(steps.length > 0 && steps.every((step) => step.trim()));
    assert(sources.length > 0 && sources.every(([name, address]) => name && new URL(address).protocol === 'https:'));
    assert.match(checked, /^\d{4}-\d{2}-\d{2}$/);
    assert.equal(new Date(checked).toISOString().slice(0, 10), checked);
  }
  for (const { endpointPlaceholder, region } of Object.values(S3_PROVIDERS)) {
    assert.match(endpointPlaceholder, /^https:\/\//);
    assert(region.trim());
  }
});

test('a provider change updates defaults and keeps values that the user enters', () => {
  const { r2, aws, other } = S3_PROVIDERS;
  const blank = Object.freeze({ endpoint: '' });
  assert.deepEqual(s3ProviderFields(r2, blank), {
    endpoint: '', endpointPlaceholder: r2.endpointPlaceholder, region: 'auto',
  });
  assert.deepEqual(s3ProviderFields(aws, blank), {
    endpoint: '', endpointPlaceholder: aws.endpointPlaceholder, region: 'us-east-1',
  });

  const filled = Object.freeze({ endpoint: 'https://s3.example.org', region: 'eu-west-3' });
  for (const provider of [r2, aws, other]) {
    assert.deepEqual(s3ProviderFields(provider, filled), {
      ...filled, endpointPlaceholder: provider.endpointPlaceholder,
    });
  }
  assert.equal(s3ProviderFields(aws, { ...filled, region: '' }).region, '');
});
