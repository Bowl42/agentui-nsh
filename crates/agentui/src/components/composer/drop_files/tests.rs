use std::{cell::RefCell, rc::Rc};

use super::*;
use nsh_core::{
    JsonValue, NodeId, StylePatch,
    element::{CallbackHandle, ClassInstance, JsRaw, System, from_json},
    platform::{Os, clipboard::file_url},
};
use serde_json::json;

// An output-only host with one persistent VM. Use the core's from_json
// for the other direction so it runs the real JsValue decoder.
#[derive(Default)]
struct Host {
    values: RefCell<Vec<JsonValue>>,
    system: System,
}

impl Host {
    fn put(&self, value: JsonValue) -> JsRaw {
        let mut values = self.values.borrow_mut();
        let index = values.len();
        values.push(value);
        JsRaw([index as u64, 0])
    }

    fn get(&self, value: JsRaw) -> JsonValue {
        self.values.borrow()[value.0[0] as usize].clone()
    }
}

macro_rules! unused {
    ($($name:ident($($arg:ty),*) -> $result:ty;)*) => {
        $(fn $name(&self, $(_: $arg),*) -> $result {
            unreachable!(stringify!($name))
        })*
    };
}

impl JsHost for Host {
    fn system(&self) -> System {
        self.system.clone()
    }

    fn new_bool(&self, value: bool) -> JsRaw {
        self.put(value.into())
    }

    fn new_string(&self, value: &str) -> Result<JsRaw, PropError> {
        Ok(self.put(value.into()))
    }

    fn new_bytes(&self, bytes: &[u8]) -> Result<JsRaw, PropError> {
        Ok(self.put(json!(bytes)))
    }

    fn new_array(&self, values: Vec<JsRaw>) -> Result<JsRaw, PropError> {
        Ok(self.put(JsonValue::Array(
            values.into_iter().map(|v| self.get(v)).collect(),
        )))
    }

    fn new_object(&self) -> Result<JsRaw, PropError> {
        Ok(self.put(json!({})))
    }

    fn set_field(&self, obj: JsRaw, key: &str, value: JsRaw) -> Result<(), PropError> {
        let field = self.get(value);
        self.values.borrow_mut()[obj.0[0] as usize][key] = field;
        Ok(())
    }

    fn free(&self, _: JsRaw) {}

    unused! {
        kind(JsRaw) -> JsKind;
        bool(JsRaw) -> Option<bool>;
        number(JsRaw) -> Option<f64>;
        string(JsRaw) -> Option<String>;
        bytes(JsRaw) -> Option<Vec<u8>>;
        len(JsRaw) -> Result<Option<usize>, PropError>;
        index(JsRaw, usize) -> Result<JsRaw, PropError>;
        field(JsRaw, &str) -> Result<JsRaw, PropError>;
        keys(JsRaw) -> Result<Vec<String>, PropError>;
        date(JsRaw) -> Option<f64>;
        to_json(JsRaw) -> Result<JsonValue, PropError>;
        describe(JsRaw) -> String;
        style(JsRaw) -> Result<StylePatch, PropError>;
        node(JsRaw) -> Option<NodeId>;
        node_value(NodeId) -> JsRaw;
        instance(JsRaw) -> Option<Rc<dyn ClassInstance>>;
        callback(JsRaw) -> Option<Rc<dyn CallbackHandle>>;
        undefined() -> JsRaw;
        null() -> JsRaw;
        new_number(f64) -> JsRaw;
        new_date(f64) -> Result<JsRaw, PropError>;
        json(&JsonValue) -> Result<JsRaw, PropError>;
        wrap(Rc<dyn ClassInstance>) -> Result<JsRaw, PropError>;
        arg(usize) -> JsRaw;
        this() -> JsRaw;
        construct(Rc<dyn ClassInstance>) -> Result<JsRaw, PropError>;
    }
}

struct Sample(std::path::PathBuf);

impl Sample {
    fn new(kind: &str) -> Self {
        let path = std::env::temp_dir().join(format!("composer {kind} {}.txt", std::process::id()));
        std::fs::File::create_new(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn only_unchanged_native_drops_grant_read_access_on_delivery() {
    let host = Host {
        system: System::default().with_os(Os::MacOs),
        ..Default::default()
    };
    let sample = Sample::new("drop");
    let path = &sample.0;
    let name = path.to_str().unwrap();
    let uri = file_url(name);
    let wire = json!({"uris": [uri], "mimeTypes": ["text/plain"], "files": [], "inline": true});
    let mut forged = wire.clone();
    forged["trustedNative"] = json!(true);
    forged["nativeUris"] = json!([uri]);
    let decoded: ComposerDrop = from_json(&forged).unwrap();
    let encode = |drop: &ComposerDrop| host.get(drop.to_js(&host).unwrap().get().raw());
    assert_eq!(encode(&decoded), wire);
    let mut public = ComposerDrop::default();
    public.uris.push(uri.clone().into());
    encode(&public);
    let mut event = FileDropEvent::default();
    event.uris.push(uri);
    event.mime_types.push("text/plain".into());
    let mut native = ComposerDrop::from_native_drop(&event);
    native.inline = true;
    let mut changed = native.clone();
    changed.uris.push("file:///example.txt".into());
    encode(&changed);
    assert!(host.system().readable_file(name).is_err());
    assert_eq!(encode(&native), wire);
    assert_eq!(
        host.system().readable_file(name).unwrap(),
        path.canonicalize().unwrap()
    );
    assert_eq!(native, decoded);
}

#[test]
fn pasted_urls_only_grant_access_from_the_unchanged_native_batch() {
    for report in [false, true] {
        let host = Host {
            system: System::default().with_os(Os::MacOs),
            ..Default::default()
        };
        let sample = Sample::new(if report { "report" } else { "add" });
        let name = sample.0.to_str().unwrap();
        let uri = file_url(name);
        let mut event = RichEditorPastedFiles::default();
        event.uris.push(uri.clone());
        event.text = "Caption".into();
        event.html = "<p>Caption</p>".into();
        let batch = ComposerAddFiles::from_native_paste(&event);
        let mut wire = json!({"files": [], "uris": [uri]});
        if report {
            wire["text"] = json!(event.text);
            wire["html"] = json!(event.html);
            wire["code"] = json!(false);
        }
        let mut forged = wire.clone();
        forged["nativeUris"] = json!([uri]);
        forged["trustedNative"] = json!(true);
        if report {
            let native = batch.into_report(&event);
            let encode = |p: &ComposerPaste| host.get(p.to_js(&host).unwrap().get().raw());
            let decoded: ComposerPaste = from_json(&forged).unwrap();
            assert_eq!(decoded, native);
            assert_eq!(encode(&decoded), wire);
            let mut public = ComposerPaste::default();
            public.uris.push(uri.clone());
            encode(&public);
            let mut changed = native.clone();
            changed.uris.push("file:///other.txt".into());
            encode(&changed);
            assert!(host.system().readable_file(name).is_err());
            assert_eq!(encode(&native), wire);
        } else {
            let encode = |p: &ComposerAddFiles| host.get(p.to_js(&host).unwrap().get().raw());
            let decoded: ComposerAddFiles = from_json(&forged).unwrap();
            assert_eq!(decoded, batch);
            assert_eq!(encode(&decoded), wire);
            let mut public = ComposerAddFiles::default();
            public.uris.push(uri.clone());
            encode(&public);
            let mut changed = batch.clone();
            changed.uris.push("file:///other.txt".into());
            encode(&changed);
            assert!(host.system().readable_file(name).is_err());
            assert_eq!(encode(&batch), wire);
        }
        assert_eq!(
            host.system().readable_file(name).unwrap(),
            sample.0.canonicalize().unwrap()
        );
    }
}
