# nu_plugin_mime_message

A Nushell plugin for parsing multipart MIME messages (like `.eml` files) using the `mail-parser` crate.

## Installation

1. Build the plugin:
   ```bash
   cargo build --release
   ```
2. Add the plugin to Nushell:
   ```bash
   plugin add target/release/nu_plugin_mime_message
   ```
3. Use the plugin in your Nushell session:
   ```bash
   plugin use mime_message
   ```

## Usage

You can pipe binary or string data containing a MIME message to the `mime-part` command.

Because Nushell's default `open` command automatically parses `.eml` files into records (and unfortunately truncates body content during this parsing), you **must** use `open --raw` to pass the original uncorrupted file data to the plugin:

```nushell
open --raw sample_email.eml | mime-part
```

### Output

The command outputs a record with the following fields:
- `subject`: The subject of the email (string)
- `from`: A list of sender addresses, each containing `name` and `address` fields.
- `to`: A list of recipient addresses.
- `date`: The date the email was sent, in RFC3339 format.
- `body_text`: The plain text body of the email.
- `body_html`: The HTML body of the email.
- `attachments`: A list of attachments. Each attachment record contains:
  - `filename`: The name of the attached file.
  - `content_type`: The MIME content type.
  - `body`: The binary payload of the attachment.
