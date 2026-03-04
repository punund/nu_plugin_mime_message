use mail_parser::*;
use nu_plugin::{serve_plugin, EvaluatedCall, MsgPackSerializer, Plugin, PluginCommand, SimplePluginCommand};
use nu_protocol::{Category, LabeledError, Signature, Type, Value, Record, Span};

struct MimePlugin;

impl Plugin for MimePlugin {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }

    fn commands(&self) -> Vec<Box<dyn PluginCommand<Plugin = Self>>> {
        vec![Box::new(MimePartCommand)]
    }
}

struct MimePartCommand;

impl SimplePluginCommand for MimePartCommand {
    type Plugin = MimePlugin;

    fn name(&self) -> &str {
        "mime-part"
    }

    fn description(&self) -> &str {
        "Parse a MIME message or mail stream from a file, string, or binary data."
    }

    fn signature(&self) -> Signature {
        Signature::build("mime-part")
            .input_output_types(vec![(Type::Any, Type::Any)])
            .category(Category::Formats)
    }

    fn run(
        &self,
        _plugin: &MimePlugin,
        _engine: &nu_plugin::EngineInterface,
        call: &EvaluatedCall,
        input: &Value,
    ) -> Result<Value, LabeledError> {
        let span = call.head;

        let bytes = match input {
            Value::String { val, .. } => val.as_bytes(),
            Value::Binary { val, .. } => val,
            Value::Record { .. } => {
                return Err(LabeledError::new("Received parsed Record instead of raw EML")
                    .with_label(
                        "Please use `open --raw <file.eml> | mime-part` to pass unparsed data.",
                        input.span()
                    ));
            }
            _ => return Err(LabeledError::new("Expected string or binary input").with_label("Input to mime-part must be string or binary", input.span())),
        };

        let mail = match MessageParser::default().parse(bytes) {
            Some(m) => m,
            None => return Err(LabeledError::new("Failed to parse MIME message").with_label("Invalid MIME format", span)),
        };

        let mut record = Record::new();

        // Subject
        if let Some(subject) = mail.subject() {
            record.push("subject", Value::string(subject, span));
        } else {
            record.push("subject", Value::nothing(span));
        }

        // From
        let mut from_vals = vec![];
        if let Some(address) = mail.from() {
            match address {
                Address::List(addrs) => {
                    for addr in addrs {
                        from_vals.push(address_to_value(addr, span));
                    }
                }
                Address::Group(groups) => {
                    for group in groups {
                        for addr in &group.addresses {
                            from_vals.push(address_to_value(addr, span));
                        }
                    }
                }
            }
        }
        record.push("from", Value::list(from_vals, span));

        // To
        let mut to_vals = vec![];
        if let Some(address) = mail.to() {
            match address {
                Address::List(addrs) => {
                    for addr in addrs {
                        to_vals.push(address_to_value(addr, span));
                    }
                }
                Address::Group(groups) => {
                    for group in groups {
                        for addr in &group.addresses {
                            to_vals.push(address_to_value(addr, span));
                        }
                    }
                }
            }
        }
        record.push("to", Value::list(to_vals, span));

        // Date
        if let Some(date) = mail.date() {
            record.push("date", Value::string(date.to_rfc3339(), span));
        } else {
            record.push("date", Value::nothing(span));
        }

        // Body Text
        if let Some(body_text) = mail.body_text(0) {
            record.push("body_text", Value::string(body_text.into_owned(), span));
        } else {
            record.push("body_text", Value::nothing(span));
        }

        // Body HTML
        if let Some(body_html) = mail.body_html(0) {
            record.push("body_html", Value::string(body_html.into_owned(), span));
        } else {
            record.push("body_html", Value::nothing(span));
        }

        // Attachments
        let mut attachments = vec![];
        for attachment in mail.attachments() {
            let mut att_rec = Record::new();
            att_rec.push(
                "filename",
                attachment.attachment_name().map(|n| Value::string(n.to_string(), span)).unwrap_or(Value::nothing(span))
            );
            
            let ct = attachment.content_type().map(|c| c.c_type.to_string()).unwrap_or_else(|| "".to_string());
            let st = attachment.content_type().map(|c| c.c_subtype.as_deref().unwrap_or("").to_string()).unwrap_or_else(|| "".to_string());
            let mime_type = if !ct.is_empty() && !st.is_empty() { format!("{}/{}", ct, st) } else { ct };
            
            att_rec.push("content_type", Value::string(mime_type, span));
            att_rec.push(
                "body",
                Value::binary(attachment.contents().to_vec(), span)
            );
            attachments.push(Value::record(att_rec, span));
        }
        record.push("attachments", Value::list(attachments, span));

        Ok(Value::record(record, span))
    }
}

fn address_to_value(addr: &Addr, span: Span) -> Value {
    let mut rec = Record::new();
    if let Some(n) = &addr.name {
        rec.push("name", Value::string(n.to_string(), span));
    } else {
        rec.push("name", Value::nothing(span));
    }
    if let Some(a) = &addr.address {
        rec.push("address", Value::string(a.to_string(), span));
    } else {
        rec.push("address", Value::nothing(span));
    }
    Value::record(rec, span)
}

fn main() {
    serve_plugin(&MimePlugin, MsgPackSerializer);
}
