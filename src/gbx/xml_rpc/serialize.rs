
use std::{collections::HashMap, io::Cursor};

use super::{ Method, Call, Response, Value, Error };

impl Method {
    pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        let mut writer = quick_xml::Writer::new(Cursor::new(&mut out));

        match self {
            Self::Call(call) => {
                if Self::write_call(&call, &mut writer).is_err() {
                    return Err(Error::WriteFailure);
                }
            }
            Self::Response(response) => {
                if Self::write_response(&response, &mut writer).is_err() {
                    return Err(Error::WriteFailure);
                }
            }
        }

        Ok(out)
    }

    fn write_call(call: &Call, writer: &mut quick_xml::Writer<Cursor<&mut Vec<u8>>>) -> Result<(), quick_xml::Error> {
        writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("methodCall")))?;

        writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("methodName")))?;
        writer.write_event(quick_xml::events::Event::Text(quick_xml::events::BytesText::new(&call.name)))?;
        writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("methodName")))?;

        Self::write_params(&call.params, writer)?;

        writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("methodCall")))?;

        Ok(())
    }

    fn write_response(response: &Response, writer: &mut quick_xml::Writer<Cursor<&mut Vec<u8>>>) -> Result<(), quick_xml::Error> {
        writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("methodResponse")))?;

        match response {
            Response::Success { params } => {
                Self::write_params(params, writer)?;
            },
            Response::Fault { code, string } => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("fault")))?;

                let mut fault_members = HashMap::new();
                fault_members.insert("faultCode".to_owned(), Value::Int(*code));
                fault_members.insert("faultString".to_owned(), Value::String(string.to_owned()));
                let fault_struct = Value::Struct(fault_members);
                Self::write_value(&fault_struct, writer)?;

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("fault")))?;
            },
        }

        writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("methodResponse")))?;

        Ok(())
    }

    fn write_params(params: &Vec<Value>, writer: &mut quick_xml::Writer<Cursor<&mut Vec<u8>>>) -> Result<(), quick_xml::Error> {
        writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("params")))?;

        for param in params {
            writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("param")))?;

            Self::write_value(param, writer)?;

            writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("param")))?;
        }

        writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("params")))?;

        Ok(())
    }

    fn write_value(value: &Value, writer: &mut quick_xml::Writer<Cursor<&mut Vec<u8>>>) -> Result<(), quick_xml::Error> {
        writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("value")))?;

        match value {
            Value::Bool(b) => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("boolean")))?;

                // trackmania is wrong here. it only accepts 0/1 as booleans
                let string = match b {
                    true => "1",
                    false => "0",
                };
                writer.write_event(quick_xml::events::Event::Text(quick_xml::events::BytesText::new(&string)))?;

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("boolean")))?;
            },
            Value::Int(i) => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("int")))?;

                writer.write_event(quick_xml::events::Event::Text(quick_xml::events::BytesText::new(&i.to_string())))?;

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("int")))?;
            },
            Value::String(s) => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("string")))?;

                writer.write_event(quick_xml::events::Event::Text(quick_xml::events::BytesText::new(&s)))?;

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("string")))?;
            },
            Value::Array(values) => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("array")))?;
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("data")))?;

                for v in values {
                    Self::write_value(v, writer)?;
                }

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("data")))?;
                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("array")))?;
            },
            Value::Struct(members) => {
                writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("struct")))?;

                for (name, value) in members {
                    writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("member")))?;

                    writer.write_event(quick_xml::events::Event::Start(quick_xml::events::BytesStart::new("name")))?;
                    writer.write_event(quick_xml::events::Event::Text(quick_xml::events::BytesText::new(name)))?;
                    writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("name")))?;

                    Self::write_value(value, writer)?;

                    writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("member")))?;
                }

                writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("struct")))?;
            },
        }

        writer.write_event(quick_xml::events::Event::End(quick_xml::events::BytesEnd::new("value")))?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::gbx::xml_rpc::{Call, Method, Response, Value};

    #[test]
    fn test_call() {
        let expected = b"<methodCall><methodName>TestMethod</methodName><params><param><value><boolean>false</boolean></value></param><param><value><int>7357</int></value></param><param><value><string>Test</string></value></param></params></methodCall>";

        let params = vec![
            Value::Bool(false),
            Value::Int(7357),
            Value::String("Test".to_owned()),
        ];
        let call = Method::Call(Call {
            name: "TestMethod".to_owned(),
            params,
        });

        let actual = call.to_bytes().unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_response() {
        let expected = b"<methodResponse><params><param><value><boolean>true</boolean></value></param></params></methodResponse>";

        let params = vec![
            Value::Bool(true),
        ];
        let response = Method::Response(Response::Success { params });

        let actual = response.to_bytes().unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_fault() {
        let expected = b"<methodResponse><fault><value><struct><member><name>faultCode</name><value><int>2</int></value></member><member><name>faultString</name><value><string>Test string.</string></value></member></struct></value></fault></methodResponse>";

        let response = Method::Response(Response::Fault { code: 2, string: "Test string.".to_owned() });

        let actual = response.to_bytes().unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_array() {
        let expected = b"<methodResponse><params><param><value><array><data><value><int>1</int></value><value><int>2</int></value><value><int>3</int></value></data></array></value></param></params></methodResponse>";

        let params = vec![
            Value::Array(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
            ]),
        ];
        let response = Method::Response(Response::Success { params });

        let actual = response.to_bytes().unwrap();

        assert_eq!(actual, expected);
    }
}
