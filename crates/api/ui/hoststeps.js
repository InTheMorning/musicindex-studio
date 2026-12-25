export function sftpLoginOptions(serverMode) {
  const options = [['key', 'Private key'], ['password', 'Password']];
  if (!serverMode) options.push(['agent', 'ssh-agent']);
  return options;
}

export const S3_PROVIDERS = {
  r2: {
    name: 'Cloudflare R2',
    endpointPlaceholder: 'https://ACCOUNT_ID.r2.cloudflarestorage.com',
    region: 'auto',
    checked: '2026-12-19',
    sources: [
      ['R2 bucket setup', 'https://developers.cloudflare.com/r2/get-started/s3/'],
      ['Public buckets', 'https://developers.cloudflare.com/r2/buckets/public-buckets/'],
      ['R2 token permissions', 'https://developers.cloudflare.com/r2/api/tokens/'],
    ],
    steps: [
      'In **R2 object storage**, select **Create bucket**.',
      'Type a bucket name. Select **Create bucket**.',
      'Open the bucket. In **Settings**, select **Add** in **Custom Domains**.',
      'Type a domain from the same Cloudflare account. Select **Continue**.',
      'Check the DNS record. Select **Connect Domain**. Wait for **Active**.',
      'Go back to **R2 object storage**. In **Account Details**, select **Manage** adjacent to **API Tokens**.',
      'Select **Create Account API token**. In **Permissions**, select **Object Read & Write**.',
      'Select **Apply to specific buckets only**. Select your bucket. Select **Create Account API token**.',
      'Copy the S3 endpoint into **Endpoint address**. Use the endpoint for your bucket’s jurisdiction.',
      'Type `auto` in **Region**. Type the bucket name in **Bucket**.',
      'Type the HTTPS address of the connected domain in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.',
      'Copy **Access Key ID** and **Secret Access Key** into **Access key ID** and **Secret access key**.',
    ],
  },
  aws: {
    name: 'Amazon S3',
    endpointPlaceholder: 'https://s3.REGION-CODE.amazonaws.com',
    region: 'us-east-1',
    checked: '2026-12-19',
    sources: [
      ['Create a bucket', 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/create-bucket-overview.html'],
      ['Public read policy', 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/WebsiteAccessPermissionsReqd.html'],
      ['Public object addresses', 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/VirtualHosting.html'],
      ['Bucket access policies', 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/example-policies-s3.html'],
      ['Create an IAM policy', 'https://docs.aws.amazon.com/IAM/latest/UserGuide/access_policies_create-console.html'],
      ['Create an IAM user', 'https://docs.aws.amazon.com/IAM/latest/UserGuide/id_users_create.html'],
      ['Create an access key', 'https://docs.aws.amazon.com/IAM/latest/UserGuide/access-keys-admin-managed.html'],
      ['Regional endpoints', 'https://docs.aws.amazon.com/general/latest/gr/s3.html'],
    ],
    steps: [
      'In the Amazon S3 console, select the AWS Region. Open **General purpose buckets**. Select **Create bucket**.',
      'Type a **Bucket name** without periods. Keep **ACLs disabled** in **Object Ownership**. Select **Create bucket**.',
      'Open **Permissions** for the bucket. In **Block public access (bucket settings)**, select **Edit**.',
      'Clear **Block all public access**. Select **Save changes**. Accept the change. If AWS refuses the policy of the next step, clear the same setting in **Block Public Access settings for this account**.',
      'In **Bucket Policy**, select **Edit**. Grant public `s3:GetObject` on `arn:aws:s3:::BUCKET-NAME/*`. Select **Save changes**.',
      'In the IAM console, open **Policies**. Select **Create policy**. In **Policy editor**, select **JSON**.',
      'Grant `s3:ListBucket` on `arn:aws:s3:::BUCKET-NAME`.',
      'In the same policy, grant `s3:GetObject`, `s3:PutObject` and `s3:DeleteObject` on `arn:aws:s3:::BUCKET-NAME/*`.',
      'Select **Next**. Type a **Policy name**. Select **Create policy**.',
      'In **Users**, select **Create user**. Type a **User name**. Keep console access off.',
      'Attach the new policy to the user. Select **Create user**.',
      'Open the user’s **Security credentials** tab. In **Access keys**, select **Create access key**.',
      'Select **Other**. Select **Next**. Select **Create access key**.',
      'Type `https://s3.REGION-CODE.amazonaws.com` in **Endpoint address**. Replace `REGION-CODE` with the bucket’s Region code.',
      'Type the same code in **Region**. Type the bucket name in **Bucket**.',
      'Type `https://BUCKET-NAME.s3.REGION-CODE.amazonaws.com` in **Public address of the bucket (optional)**. Replace `BUCKET-NAME` and `REGION-CODE` with your values. If you use **Folder in the bucket**, add the folder to the end of the address.',
      'Copy the access key ID into **Access key ID**. Select **Show** to copy the key into **Secret access key**.',
    ],
  },
  other: {
    name: 'Other S3 provider',
    endpointPlaceholder: 'https://s3.example.com',
    region: 'auto',
    checked: '2026-12-19',
    sources: [['S3 conditional writes', 'https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html']],
    steps: [
      'Use a provider that supports `If-Match` and `If-None-Match` on `PutObject`. Make a bucket at that provider.',
      'Set a public HTTPS address with read access to the files.',
      'Make a key with read, write, list and delete permissions for this bucket only.',
      'Copy the S3 API address into **Endpoint address**. Type the provider’s Region code in **Region**.',
      'Type the bucket name in **Bucket**. In **Address style**, select the style that your provider specifies.',
      'Type the public HTTPS address in **Public address of the bucket (optional)**. If you use **Folder in the bucket**, add the folder to the end of the address.',
      'Copy the two key values into **Access key ID** and **Secret access key**.',
    ],
  },
};

export const HOST_STEPS = {
  sftp: {
    name: 'SFTP server',
    checked: '2026-12-19',
    sources: [
      ['SFTP commands', 'https://man.openbsd.org/sftp'],
      ['SSH key generation', 'https://man.openbsd.org/ssh-keygen'],
    ],
    steps: [
      'Find the server, port and user name in your provider’s SFTP settings. Type them in **Server**, **Port** and **User name**.',
      'In your SFTP client, open the folder that the website publishes. Use `pwd` to show its path.',
      'Type that path in **Folder on the server**.',
      'Type the HTTPS address for the same folder in **Public address of the folder (optional)**.',
      'For key login, run `ssh-keygen -t ed25519 -f studio-sftp` in a terminal to make an SSH key pair.',
      'Add `studio-sftp.pub` to your SFTP account’s authorized keys.',
      'In **Login**, select **Private key**. Paste the contents of `studio-sftp` into **Private key**.',
      'If you set a passphrase, type it in **Passphrase of the key (optional)**.',
    ],
  },
  nsite: {
    name: 'nsite site',
    checked: '2026-12-19',
    sources: [
      ['Browser signer', 'https://github.com/nostr-protocol/nips/blob/master/07.md'],
      ['Remote signer', 'https://github.com/nostr-protocol/nips/blob/master/46.md'],
      ['Nostr relay list', 'https://github.com/nostr-protocol/nips/blob/master/65.md'],
    ],
    steps: [
      'For signer login, open your Nostr signer. In **Signing**, select **My signer**. Select **Use My Signer**.',
      'Approve the request in the browser extension. If Studio shows a QR code, scan it with your remote signer.',
      'To use a private key, select **Key in the vault**. Paste the nsec into **Private key of the site**.',
      'Check the addresses that Studio fills in **Relays** and **Blossom servers**.',
      'If a list is empty, type relay addresses in **Relays** and upload server addresses in **Blossom servers**.',
      'Type one address on each line. Relay addresses start with `wss://`.',
      'If you have no release yet, type a name in **Site name**.',
    ],
  },
  manual: {
    name: 'Upload it yourself',
    checked: '2026-12-19',
    sources: [['Example file manager', 'https://docs.cpanel.net/cpanel/files/file-manager/']],
    steps: [
      'Open your site’s file manager. Find the folder that the site publishes.',
      'In cPanel, open **File Manager**. In **Settings**, use **Document Root for:** to find the folder for your domain.',
      'Open a file from that folder in a browser. Copy its HTTPS address without the file name.',
      'If your site keeps folder and file names, paste that address into **Public address of the folder (recommended)**.',
      'If your site renames files, paste each public file address into Studio after you upload the file.',
    ],
  },
};

export function s3ProviderFields(provider, values) {
  return {
    endpoint: values.endpoint,
    endpointPlaceholder: provider.endpointPlaceholder,
    region: values.region ?? provider.region,
  };
}
