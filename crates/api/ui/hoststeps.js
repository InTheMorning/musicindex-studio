import { t } from './text.js';

export function sftpLoginOptions(serverMode) {
  const options = [['key', t('hoststeps-private-key')], ['password', t('hoststeps-password')]];
  if (!serverMode) options.push(['agent', 'ssh-agent']);
  return options;
}

export const S3_PROVIDERS = {
  r2: {
    name: 'Cloudflare R2',
    endpointPlaceholder: 'https://ACCOUNT_ID.r2.cloudflarestorage.com',
    region: 'auto',
    checked: '2026-12-19',
    get sources() { return [
      [t('hoststeps-r2-bucket-setup'), 'https://developers.cloudflare.com/r2/get-started/s3/'],
      [t('hoststeps-public-buckets'), 'https://developers.cloudflare.com/r2/buckets/public-buckets/'],
      [t('hoststeps-r2-token-permissions'), 'https://developers.cloudflare.com/r2/api/tokens/'],
    ]; },
    get steps() { return [
      t('hoststeps-in-r2-object-storage-select'),
      t('hoststeps-type-a-bucket-name-select'),
      t('hoststeps-open-the-bucket-in-settings'),
      t('hoststeps-type-a-domain-from-the'),
      t('hoststeps-check-the-dns-record-select'),
      t('hoststeps-go-back-to-r2-object'),
      t('hoststeps-select-create-account-api-token'),
      t('hoststeps-select-apply-to-specific-buckets'),
      t('hoststeps-copy-the-s3-endpoint-into'),
      t('hoststeps-type-auto-in-region-type'),
      t('hoststeps-type-the-https-address-of'),
      t('hoststeps-copy-access-key-id-and'),
    ]; },
  },
  aws: {
    name: 'Amazon S3',
    endpointPlaceholder: 'https://s3.REGION-CODE.amazonaws.com',
    region: 'us-east-1',
    checked: '2026-12-19',
    get sources() { return [
      [t('hoststeps-create-a-bucket'), 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/create-bucket-overview.html'],
      [t('hoststeps-public-read-policy'), 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/WebsiteAccessPermissionsReqd.html'],
      [t('hoststeps-public-object-addresses'), 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/VirtualHosting.html'],
      [t('hoststeps-bucket-access-policies'), 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/example-policies-s3.html'],
      [t('hoststeps-create-an-iam-policy'), 'https://docs.aws.amazon.com/IAM/latest/UserGuide/access_policies_create-console.html'],
      [t('hoststeps-create-an-iam-user'), 'https://docs.aws.amazon.com/IAM/latest/UserGuide/id_users_create.html'],
      [t('hoststeps-create-an-access-key'), 'https://docs.aws.amazon.com/IAM/latest/UserGuide/access-keys-admin-managed.html'],
      [t('hoststeps-regional-endpoints'), 'https://docs.aws.amazon.com/general/latest/gr/s3.html'],
    ]; },
    get steps() { return [
      t('hoststeps-in-the-amazon-s3-console'),
      t('hoststeps-type-a-bucket-name-without'),
      t('hoststeps-open-permissions-for-the-bucket'),
      t('hoststeps-clear-block-all-public-access'),
      t('hoststeps-in-bucket-policy-select-edit'),
      t('hoststeps-in-the-iam-console-open'),
      t('hoststeps-grant-s3-listbucket-on-arn'),
      t('hoststeps-in-the-same-policy-grant'),
      t('hoststeps-select-next-type-a-policy'),
      t('hoststeps-in-users-select-create-user'),
      t('hoststeps-attach-the-new-policy-to'),
      t('hoststeps-open-the-users-security-credentials'),
      t('hoststeps-select-other-select-next-select'),
      t('hoststeps-type-https-s3-region-code'),
      t('hoststeps-type-the-same-code-in'),
      t('hoststeps-type-https-bucket-name-s3'),
      t('hoststeps-copy-the-access-key-id'),
    ]; },
  },
  other: {
    get name() { return t('hoststeps-other-s3-provider'); },
    endpointPlaceholder: 'https://s3.example.com',
    region: 'auto',
    checked: '2026-12-19',
    get sources() { return [[t('hoststeps-s3-conditional-writes'), 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html']]; },
    get steps() { return [
      t('hoststeps-use-a-provider-that-supports'),
      t('hoststeps-set-a-public-https-address'),
      t('hoststeps-make-a-key-with-read'),
      t('hoststeps-copy-the-s3-api-address'),
      t('hoststeps-type-the-bucket-name-in'),
      t('hoststeps-type-the-public-https-address'),
      t('hoststeps-copy-the-two-key-values'),
    ]; },
  },
};

export const HOST_STEPS = {
  sftp: {
    get name() { return t('hoststeps-sftp-server'); },
    checked: '2026-12-19',
    get sources() { return [
      [t('hoststeps-sftp-commands'), 'https://man.openbsd.org/sftp'],
      [t('hoststeps-ssh-key-generation'), 'https://man.openbsd.org/ssh-keygen'],
    ]; },
    get steps() { return [
      t('hoststeps-find-the-server-port-and'),
      t('hoststeps-in-your-sftp-client-open'),
      t('hoststeps-type-that-path-in-folder'),
      t('hoststeps-type-the-https-address-for'),
      t('hoststeps-for-key-login-run-ssh'),
      t('hoststeps-add-studio-sftp-pub-to'),
      t('hoststeps-in-login-select-private-key'),
      t('hoststeps-if-you-set-a-passphrase'),
    ]; },
  },
  nsite: {
    get name() { return t('hoststeps-nsite-site'); },
    checked: '2026-12-19',
    get sources() { return [
      [t('hoststeps-browser-signer'), 'https://github.com/nostr-protocol/nips/blob/master/07.md'],
      [t('hoststeps-remote-signer'), 'https://github.com/nostr-protocol/nips/blob/master/46.md'],
      [t('hoststeps-nostr-relay-list'), 'https://github.com/nostr-protocol/nips/blob/master/65.md'],
    ]; },
    get steps() { return [
      t('hoststeps-for-signer-login-open-your'),
      t('hoststeps-approve-the-request-in-the'),
      t('hoststeps-to-use-a-private-key'),
      t('hoststeps-check-the-addresses-that-studio'),
      t('hoststeps-if-a-list-is-empty'),
      t('hoststeps-type-one-address-on-each'),
      t('hoststeps-if-you-have-no-release'),
    ]; },
  },
  manual: {
    get name() { return t('hoststeps-upload-it-yourself'); },
    checked: '2026-12-19',
    get sources() { return [[t('hoststeps-example-file-manager'), 'https://docs.cpanel.net/cpanel/files/file-manager/']]; },
    get steps() { return [
      t('hoststeps-open-your-sites-file-manager'),
      t('hoststeps-in-cpanel-open-file-manager'),
      t('hoststeps-open-a-file-from-that'),
      t('hoststeps-if-your-site-keeps-folder'),
      t('hoststeps-if-your-site-renames-files'),
    ]; },
  },
};

export function s3ProviderFields(provider, values) {
  return {
    endpoint: values.endpoint,
    endpointPlaceholder: provider.endpointPlaceholder,
    region: values.region ?? provider.region,
  };
}
