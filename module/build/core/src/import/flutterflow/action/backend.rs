//! The backend actions of the archive: Firestore's (create, update, delete, read a document, query a collection),
//! Supabase's (insert, update, delete, query rows), and the authentication's.

use super::*;

/// A Supabase filter's relation as `action_exports::filter_dart` reads it (`column <op> value`).
fn relation_op(relation: &str) -> &'static str {
    match relation {
        "NOT_EQUAL_TO" | "NOT_EQUALS" => "!=", "GREATER_THAN" => ">", "LESS_THAN" => "<",
        "GREATER_THAN_OR_EQUAL_TO" => ">=", "LESS_THAN_OR_EQUAL_TO" => "<=", _ => "=",
    }
}

impl Reader<'_> {
    /// A value as a code expression (`Source::CustomExpression`) over the variables its code reads.
    pub(super) fn expression(&mut self, code: String, args: BTreeMap<String, Input>, ty: Option<VarType>) -> String {
        let mut args = args;
        args.insert("expression".into(), Input::literal(VarType::String, code));
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
        b.args = args;
        b.ty = ty.or(Some(VarType::Json));
        bound_value(&b)
    }

    /// A Firestore write's fields (`write.updates`): « name: value » lines, a field's operation (increment, array union
    /// or remove, server time) as its Dart (`FieldValue.…`).
    fn document_fields(&mut self, write: Option<&Value>, owner: Owner) -> String {
        let updates: Vec<Value> = match write.and_then(|w| w.get("updates")) {
            Some(Value::Object(o)) => o.values().cloned().collect(),
            Some(Value::Array(a)) => a.clone(),
            _ => vec![],
        };
        let mut lines = vec![];
        for u in &updates {
            let Some(name) = text_of(u, "fieldIdentifier.name") else { continue };
            let value = if let Some(f) = u.get("fieldValue") {
                let mut args = BTreeMap::new();
                let operand = |this: &mut Self, x: Option<&Value>, args: &mut BTreeMap<String, Input>| x.and_then(|x| this.dart(x, owner, args, &mut vec![]));
                match text_of(f, "fieldValue").as_deref() {
                    Some("INCREMENT") => match operand(self, f.get("increment"), &mut args) { Some(x) => self.expression(format!("FieldValue.increment(num.tryParse(({x}).toString()) ?? 0)"), args, None), None => String::new() },
                    Some("DECREMENT") => match operand(self, f.get("decrement").or_else(|| f.get("increment")), &mut args) { Some(x) => self.expression(format!("FieldValue.increment(-(num.tryParse(({x}).toString()) ?? 0))"), args, None), None => String::new() },
                    Some("FIRESTORE_ARRAY_UNION") => match operand(self, f.get("value"), &mut args) { Some(x) => self.expression(format!("FieldValue.arrayUnion([{x}])"), args, None), None => String::new() },
                    Some("FIRESTORE_ARRAY_REMOVE") => match operand(self, f.get("value"), &mut args) { Some(x) => self.expression(format!("FieldValue.arrayRemove([{x}])"), args, None), None => String::new() },
                    Some("FIRESTORE_SERVER_TIMESTAMP") => self.expression("FieldValue.serverTimestamp()".into(), args, None),
                    Some("FIRESTORE_DELETE") | Some("DELETE") => self.expression("FieldValue.delete()".into(), args, None),
                    _ => self.value(f.get("value"), owner, None),
                }
            } else if u.get("uploadVariableNodeKey").is_some() || u.get("uploadVariableNodeKeyRef").is_some() {
                // The file the page's last Upload Media action uploaded (its output).
                self.expression("(uploadedFileUrls['uploadedFileUrl'] ?? '')".into(), BTreeMap::new(), Some(VarType::String))
            } else if u.get("datePickerNodeKey").is_some() || u.get("datePickerNodeKeyRef").is_some() {
                self.expression("datePicked".into(), BTreeMap::new(), Some(VarType::DateTime))
            } else if let Some(x) = u.get("dataStructFieldUpdate") {
                self.value(Some(x), owner, None)
            } else {
                self.value(Some(u), owner, None)
            };
            lines.push(format!("{name}: {value}"));
        }
        lines.join("\n")
    }

    /// The collection a document reference points at (its declared type), for a write that doesn't name it.
    fn reference_collection(v: Option<&Value>) -> Option<String> {
        let mut stack = vec![v?.clone()];
        while let Some(x) = stack.pop() {
            match x {
                Value::Object(o) => {
                    if let Some(n) = o.get("collectionIdentifier").and_then(|c| text_of(c, "name")) { return Some(n); }
                    stack.extend(o.into_iter().map(|(_, y)| y));
                }
                Value::Array(a) => stack.extend(a),
                _ => {}
            }
        }
        None
    }

    /// `database: {createDocument | updateDocument | deleteDocument | readDocument | firestoreQuery | postgresAction}`.
    pub(super) fn database(&mut self, v: &Value, owner: Owner, body: &Value, output: &str) -> Result<Vec<Action>, String> {
        let call = |id: &str| crate::action::def(id).map(crate::action::new_call).ok_or_else(|| format!("{id} isn't in the catalogue"));
        let reference = |this: &mut Self, r: Option<&Value>| -> String {
            match r {
                Some(r) if r.get("variable").is_some() || r.get("source").is_some() => {
                    let wrapped = if r.get("variable").is_some() { r.clone() } else { serde_json::json!({ "variable": r }) };
                    this.value(Some(&wrapped), owner, Some(VarType::DocumentReference))
                }
                _ => String::new(),
            }
        };
        let mut c = if let Some(d) = v.get("createDocument") {
            let mut c = call("create_document")?;
            c.params.insert("collection".into(), text_of(d, "collectionIdentifier.name").unwrap_or_default());
            let fields = self.document_fields(d.get("write"), owner);
            c.params.insert("fields".into(), fields);
            // A parent left unset (a widget state of no widget: FlutterFlow writes none) isn't one.
            if d.get("parentReference").is_some_and(|p| p.as_object().is_some_and(|o| !o.is_empty()) && !names_nothing(p)) { let parent = reference(self, d.get("parentReference")); c.params.insert("parent".into(), parent); }
            if d.get("documentId").is_some() { let id = self.value(d.get("documentId"), owner, Some(VarType::String)); c.params.insert("document_id".into(), id); }
            c.output = output.to_string();
            c
        } else if let Some(d) = v.get("updateDocument") {
            let mut c = call("update_document")?;
            let document = reference(self, d.get("reference"));
            c.params.insert("document".into(), document);
            let fields = self.document_fields(d.get("write"), owner);
            c.params.insert("fields".into(), fields);
            if let Some(col) = text_of(d, "collectionIdentifier.name").or_else(|| Self::reference_collection(d.get("reference"))) { c.params.insert("collection".into(), col); }
            c
        } else if let Some(d) = v.get("deleteDocument") {
            let mut c = call("delete_document")?;
            let document = reference(self, d.get("reference"));
            c.params.insert("document".into(), document);
            c
        } else if let Some(d) = v.get("readDocument") {
            let mut c = call("read_document")?;
            let document = reference(self, d.get("reference"));
            c.params.insert("document".into(), document);
            if let Some(col) = Self::reference_collection(d.get("reference")).or_else(|| Self::reference_collection(v.get("returnParameter"))) { c.params.insert("collection".into(), col); }
            c.output = if output.is_empty() { "readDocument".into() } else { output.to_string() };
            c
        } else if let Some(q) = v.get("firestoreQuery") {
            let mut c = call("query_collection")?;
            c.params.insert("collection".into(), text_of(q, "collectionIdentifier.name").unwrap_or_default());
            let mut filters = vec![];
            let items = q.pointer("/where/filters").and_then(Value::as_array).cloned().unwrap_or_default();
            for f in &items {
                let f = f.get("baseFilter").unwrap_or(f);
                let Some(field) = text_of(f, "collectionFieldIdentifier.name") else { continue };
                let value = self.value(f.get("value").or(Some(f)), owner, None);
                filters.push(format!("{field} {} {value}", relation_op(&text_of(f, "relation").unwrap_or_default())));
            }
            c.params.insert("filter".into(), filters.join("\n"));
            if let Some(n) = text_of(q, "limit") { c.params.insert("limit".into(), n); }
            c.params.insert("single".into(), (flag(q, "returnSingleDocument") == Some(true)).to_string());
            c.output = if output.is_empty() { "queryResult".into() } else { output.to_string() };
            c
        } else if let Some(pg) = v.get("postgresAction") {
            let table = text_of(pg, "tableIdentifier.name").unwrap_or_default();
            let kind = if pg.get("insert").is_some() { "insert_row" } else if pg.get("update").is_some() { "update_row" } else if pg.get("delete").is_some() { "delete_row" } else { "query_rows" };
            let mut c = call(kind)?;
            c.params.insert("table".into(), table);
            let mut fields = vec![];
            for u in pg.pointer("/data/updates").and_then(Value::as_array).cloned().unwrap_or_default() {
                let Some(name) = text_of(&u, "fieldIdentifier.name") else { continue };
                let value = self.value(u.get("value"), owner, None);
                fields.push(format!("{name}: {value}"));
            }
            if kind != "delete_row" && kind != "query_rows" { c.params.insert("fields".into(), fields.join("\n")); }
            let mut filters = vec![];
            for f in pg.pointer("/matchingRowsQuery/filters").or_else(|| pg.pointer("/matchingRowsQuery/legacyFilters")).and_then(Value::as_array).cloned().unwrap_or_default() {
                let Some(field) = text_of(&f, "fieldIdentifier.name") else { continue };
                let value = self.value(f.get("value"), owner, None);
                filters.push(format!("{field} {} {value}", relation_op(&text_of(&f, "relation").unwrap_or_default())));
            }
            c.params.insert("filter".into(), filters.join("\n"));
            if kind == "query_rows" || flag(pg, "returnMatchingRows") == Some(true) || !output.is_empty() {
                c.output = if output.is_empty() { "rows".into() } else { output.to_string() };
            }
            c
        } else {
            let what = v.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
            return Err(format!("a database action of another kind ({what})"));
        };
        if flag(body, "disableAction") == Some(true) { c.disabled = true; }
        Ok(vec![Action::Do(c)])
    }

    /// A text field's value, by the field's key.
    fn field_value(&self, key: Option<String>) -> String {
        let Some(id) = key.and_then(|k| self.keys.widgets.get(&k).copied()) else { return String::new() };
        let mut b = Binding::new(Source::WidgetState, id.to_string());
        b.ty = crate::studio::find_node(self.project, id).and_then(|n| crate::editor::data::variable_sources::value_type(n.kind));
        bound_value(&b)
    }

    /// An authentication setting: its variable, else the text field it names.
    fn auth_value(&mut self, v: &Value, variable: &str, field: &str, owner: Owner) -> String {
        match v.get(variable).filter(|x| x.as_object().is_some_and(|o| o.contains_key("source"))) {
            Some(x) => self.value(Some(&serde_json::json!({ "variable": x })), owner, Some(VarType::String)),
            None => self.field_value(text_of(v, &format!("{field}.key"))),
        }
    }

    /// The page an authentication action opens after it (FlutterFlow's « auto navigate »: the logged-in page after a
    /// sign-in, the entry page after a sign-out), unless it says not to.
    pub(super) fn auth_page(&self, v: &Value, page: &str) -> String {
        if flag(v, "disableAutoNavigate") == Some(true) { return String::new(); }
        yaml(self.files, "app-details.yaml").and_then(|d| text_of(&d, &format!("authPageInfo.{page}.key")))
            .and_then(|k| self.keys.pages.get(&k)).map(|id| id.to_string()).unwrap_or_default()
    }

    /// The authentication actions besides Log Out and custom authentication's.
    pub(super) fn auth(&mut self, kind: &str, v: &Value, owner: Owner) -> Result<ActionCall, String> {
        let call = |id: &str| crate::action::def(id).map(crate::action::new_call).ok_or_else(|| format!("{id} isn't in the catalogue"));
        let provider = match text_of(v, "provider").as_deref() {
            Some("GOOGLE") => "Google", Some("APPLE") => "Apple", Some("ANONYMOUS") => "Anonymous", Some("GITHUB") => "GitHub", Some("JWT") | Some("JWT_TOKEN") => "JWT Token",
            _ => "Email",
        };
        Ok(match kind {
            "LOGIN" | "CREATE_ACCOUNT" if kind == "LOGIN" || provider != "Email" => {
                let mut c = call("login")?;
                c.params.insert("provider".into(), provider.into());
                if provider == "Email" {
                    let email = self.auth_value(v, "emailVariable", "emailFieldKeyRef", owner);
                    let password = self.auth_value(v, "passwordVariable", "passwordFieldKeyRef", owner);
                    c.params.insert("email".into(), email);
                    c.params.insert("password".into(), password);
                } else if provider == "JWT Token" {
                    let token = self.auth_value(v, "jwtTokenVariable", "jwtTokenFieldKeyRef", owner);
                    c.params.insert("password".into(), token);
                }
                c.params.insert("then".into(), self.auth_page(v, "homePageNodeKeyRef"));
                c
            }
            "CREATE_ACCOUNT" => {
                let mut c = call("create_account")?;
                let email = self.auth_value(v, "emailVariable", "emailFieldKeyRef", owner);
                let password = self.auth_value(v, "passwordVariable", "passwordFieldKeyRef", owner);
                let confirm = self.auth_value(v, "confirmPasswordVariable", "confirmPasswordFieldKeyRef", owner);
                c.params.insert("email".into(), email);
                c.params.insert("password".into(), password.clone());
                // No confirmation field: the password itself (FlutterFlow checks only a confirmation it has).
                c.params.insert("confirm".into(), if confirm.is_empty() { password } else { confirm });
                c.params.insert("then".into(), self.auth_page(v, "homePageNodeKeyRef"));
                c
            }
            "RESET_PASSWORD" => {
                let mut c = call("reset_password")?;
                let email = self.auth_value(v, "emailVariable", "emailFieldKeyRef", owner);
                c.params.insert("email".into(), email);
                c
            }
            "UPDATE_PASSWORD" => {
                let mut c = call("update_password")?;
                let password = self.auth_value(v, "passwordVariable", "passwordFieldKeyRef", owner);
                c.params.insert("password".into(), password);
                c
            }
            "UPDATE_EMAIL" => {
                let mut c = call("update_email")?;
                let email = self.auth_value(v, "emailVariable", "emailFieldKeyRef", owner);
                c.params.insert("email".into(), email);
                c
            }
            "DELETE_USER" => call("delete_user")?,
            "VERIFY_EMAIL" | "SEND_EMAIL_VERIFICATION" => call("send_email_verification")?,
            "PHONE_SIGN_IN" => {
                let mut c = call("phone_sign_in")?;
                let phone = self.auth_value(v, "phoneVariable", "phoneFieldKeyRef", owner);
                let phone = if phone.is_empty() { self.field_value(text_of(v, "phoneFieldKey")) } else { phone };
                c.params.insert("phone".into(), phone);
                let page = text_of(v, "smsCodeVerifyPageNodeKeyRef.key").or_else(|| text_of(v, "verifySmsCodePassedParameters.widgetClassNodeKeyRef.key"))
                    .and_then(|k| self.keys.pages.get(&k)).map(|id| id.to_string()).unwrap_or_default();
                c.params.insert("verify_page".into(), page);
                if let Some(passed) = v.get("verifySmsCodePassedParameters") { self.passed(&mut c, &serde_json::json!({ "passedParameters": passed }), owner); }
                c
            }
            "VERIFY_SMS_CODE" => {
                let mut c = call("verify_sms_code")?;
                let code = self.auth_value(v, "smsCodeVariable", "smsCodeFieldKeyRef", owner);
                c.params.insert("code".into(), code);
                c.params.insert("then".into(), self.auth_page(v, "homePageNodeKeyRef"));
                c
            }
            other => return Err(format!("authentication action {other} isn't one this build has")),
        })
    }
}
