use std::collections::HashMap;

use super::{ Method, Call, Response, Value, Error };

impl Method {
    pub fn from_bytes(input: &[u8]) -> Result<Self, Error> {
        let input_str = match str::from_utf8(input) {
            Ok(v) => v,
            Err(e) => return Err(Error::MalformedInput),
        };

        let mut reader = quick_xml::Reader::from_str(input_str);

        let is_call;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "methodCall" => {
                            is_call = true;
                            break;
                        },
                        "methodResponse" => {
                            is_call = false;
                            break;
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                },
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }

        if is_call {
            let call = Self::parse_call(&mut reader)?;
            Ok(Self::Call(call))
        } else {
            let response = Self::parse_response(&mut reader)?;
            Ok(Self::Response(response))
        }
    }

    fn parse_call(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Call, Error> {
        let mut method_name = None;
        let mut params = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "params" => {
                            params = Some(Self::parse_params(reader)?);
                        },
                        "methodName" => {
                            method_name = Some(Self::parse_method_name(reader)?);
                        },
                        _ => {
                            println!("unexpected tag at start of call");
                            return Err(Error::UnexpectedTag);
                        },
                    };
                },
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "methodCall" => {
                            break;
                        },
                        _ => {
                            println!("unexpected tag at end of call");
                            return Err(Error::MalformedInput);
                        },    // TODO: error
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }

        if let Some(name) = method_name && let Some(params) = params {
            Ok(Call {
                name,
                params,
            })
        } else {
            Err(Error::MalformedInput)
        }
    }

    fn parse_response(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Response, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "params" => {
                            let params = Self::parse_params(reader)?;
                            value = Some(Response::Success { params });
                        },
                        "fault" => {
                            let fault_value = Self::parse_fault(reader)?;

                            if let Value::Struct(v) = fault_value {
                                let code = if let Some(Value::Int(code)) = v.get("faultCode") {
                                    *code
                                } else {
                                    return Err(Error::MalformedInput);
                                };

                                let string = if let Some(Value::String(string)) = v.get("faultString") {
                                    string.clone()
                                } else {
                                    return Err(Error::MalformedInput);
                                };

                                return Ok(Response::Fault { code, string })
                            } else {
                                return Err(Error::MalformedInput);
                            }
                        },
                        _ => return Err(Error::UnexpectedTag),
                    };
                },
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "methodResponse" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                return Err(Error::MalformedInput);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_fault(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Value, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "value" => {
                            value = Some(Self::parse_value(reader)?);
                        },
                        _ => {
                            eprintln!("Unexpected tag in fault start");
                            return Err(Error::UnexpectedTag)
                        },
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "fault" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("Unexpected tag in fault end");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_params(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Vec<Value>, Error> {
        let mut value = Vec::new();
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "param" => {
                            value.push(Self::parse_param(reader)?);
                        },
                        _ => {
                            eprintln!("Unexpected tag in params start");
                            return Err(Error::UnexpectedTag);
                        },
                    };
                },
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "params" => {
                            return Ok(value);
                        },
                        _ => {
                            eprintln!("Unexpected tag in params end");
                            return Err(Error::MalformedInput);
                        },    // TODO: error
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_param(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Value, Error> {
        // <param> is stupid. it only contains one <value>. so why have the tag?

        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "value" => {
                            value = Some(Self::parse_value(reader)?);
                        },
                        _ => {
                            eprintln!("Unexpected tag in param start");
                            return Err(Error::UnexpectedTag);
                        },
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "param" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("Unexpected tag in param end");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_value(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Value, Error> {
        // read type tag, or if it's missing, it's a string.
        // why is this the only time they decided to provide the option to be
        // brief???
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    // only parse as a string if we haven't found other tags.
                    if value.is_none() || !s.trim_ascii_end().is_empty() {
                        value = Some(Value::String(s.to_string()));
                    }
                }
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "int" | "i4" => {
                            let v = Self::parse_int(reader)?;
                            value = Some(Value::Int(v));
                        },
                        "boolean" => {
                            let v = Self::parse_bool(reader)?;
                            value = Some(Value::Bool(v));
                        }
                        "string" => {
                            let v = Self::parse_string(reader)?;
                            value = Some(Value::String(v));
                        }
                        "array" => {
                            let v = Self::parse_array(reader)?;
                            value = Some(Value::Array(v));
                        }
                        "struct" => {
                            let v = Self::parse_struct(reader)?;
                            value = Some(Value::Struct(v));
                        }
                        _ => {
                            println!("Unrecognized value type: {}", e.local_name().into_inner());
                            return Err(Error::UnexpectedTag)
                        }
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "value" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("Unexpected tag in value end: {}", e.local_name().into_inner());
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_int(reader: &mut quick_xml::Reader<&[u8]>) -> Result<i32, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    match s.parse() {
                        Ok(v) => value = Some(v),
                        Err(e) => {
                            println!("failed to read value: {}", e);
                            return Err(Error::MalformedInput);
                        },
                    }
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "int" | "i4" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("Int missing value!");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_bool(reader: &mut quick_xml::Reader<&[u8]>) -> Result<bool, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    match s.parse() {
                        Ok(v) => value = Some(v),
                        Err(e) => {
                            // retry as a number
                            match s.parse::<u32>() {
                                Ok(n) => value = Some(n != 0),
                                Err(e) => {
                                    return Err(Error::MalformedInput);
                                },
                            }
                        },
                    }
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "boolean" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("Bool missing value!");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_string(reader: &mut quick_xml::Reader<&[u8]>) -> Result<String, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    value = Some(s.to_string());
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "string" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                return Ok("".to_owned());
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_method_name(reader: &mut quick_xml::Reader<&[u8]>) -> Result<String, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    value = Some(s.to_string());
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "methodName" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("unexpected tag in method name");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_struct_name(reader: &mut quick_xml::Reader<&[u8]>) -> Result<String, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Text(s)) => {
                    let st = s.to_string();
                    value = Some(st);
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "name" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                eprintln!("unexpected tag in struct name");
                                return Err(Error::UnexpectedTag);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_array(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Vec<Value>, Error> {
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "data" => {
                            value = Some(Self::parse_array_data(reader)?);
                        },
                        _ => return Err(Error::UnexpectedTag),
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "array" => {
                            if let Some(v) = value {
                                return Ok(v);
                            } else {
                                return Err(Error::MalformedInput);
                            }
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_array_data(reader: &mut quick_xml::Reader<&[u8]>) -> Result<Vec<Value>, Error> {
        let mut value = Vec::new();
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "value" => {
                            value.push(Self::parse_value(reader).unwrap());
                        },
                        _ => return Err(Error::UnexpectedTag),
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "data" => {
                            return Ok(value);
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_struct(reader: &mut quick_xml::Reader<&[u8]>) -> Result<HashMap<String, Value>, Error> {
        // array needs everything wrapped in a <data> tag, struct doesn't.
        // they just sort of rolled a dice to figure this protocol out.
        let mut structt = HashMap::new();
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "member" => {
                            let (name, value) = Self::parse_struct_member(reader)?;
                            structt.insert(name, value);
                        },
                        _ => return Err(Error::UnexpectedTag),
                    };
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "struct" => {
                            return Ok(structt);
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }
    }

    fn parse_struct_member(reader: &mut quick_xml::Reader<&[u8]>) -> Result<(String, Value), Error> {
        let mut struct_name = None;
        let mut value = None;
        loop {
            match reader.read_event() {
                Ok(quick_xml::events::Event::Start(e)) => {
                    match e.local_name().into_inner() {
                        "value" => {
                            value = Some(Self::parse_value(reader)?);
                        },
                        "name" => {
                            struct_name = Some(Self::parse_struct_name(reader)?);
                        },
                        _ => return Err(Error::UnexpectedTag),
                    };
                },
                Ok(quick_xml::events::Event::End(e)) => {
                    match e.local_name().into_inner() {
                        "member" => {
                            break;
                        },
                        _ => return Err(Error::MalformedInput),
                    };
                }
                Err(e) => {
                    return Err(Error::MalformedInput);
                }
                _ => {}
            }
        }

        if let Some(name) = struct_name && let Some(value) = value {

            Ok((name, value))
        } else {
            Err(Error::MalformedInput)
        }
    }
}

#[cfg(test)]
mod test {
    use crate::gbx::xml_rpc::{Response, Value};

    use super::Method;

    #[test]
    fn test_string_call() {
        let string_tagged = b"<?xml version=\"1.0\"?>
            <methodCall>
                <methodName>TestMethod</methodName>
                <params>
                    <param>
                        <value><string>test</string></value>
                    </param>
                </params>
            </methodCall>";
        let string_untagged = b"<?xml version=\"1.0\"?>
            <methodCall>
                <methodName>TestMethod</methodName>
                <params>
                    <param>
                        <value>test</value>
                    </param>
                </params>
            </methodCall>";

        let call_tagged = match Method::from_bytes(string_tagged).unwrap() {
            Method::Call(call) => call,
            Method::Response(_) => panic!("Call parsed as response!"),
        };
        assert_eq!(call_tagged.name, "TestMethod");
        assert_eq!(call_tagged.params.len(), 1);
        assert_eq!(call_tagged.params[0], Value::String("test".to_owned()));

        let call_untagged = match Method::from_bytes(string_untagged).unwrap() {
            Method::Call(call) => call,
            Method::Response(_) => panic!("Call parsed as response!"),
        };
        assert_eq!(call_untagged.name, "TestMethod");
        assert_eq!(call_untagged.params.len(), 1);
        assert_eq!(call_untagged.params[0], Value::String("test".to_owned()));
    }

    #[test]
    fn test_call() {
        let b = b"<?xml version=\"1.0\"?>
            <methodCall>
                <methodName>TestMethod</methodName>
                <params>
                    <param>
                        <value><string>test</string></value>
                    </param>
                    <param>
                        <value><int>7357</int></value>
                    </param>
                    <param>
                        <value><boolean>true</boolean></value>
                    </param>
                    <param>
                        <value><array>
                            <data>
                                <value><string>one</string></value>
                                <value><string>two</string></value>
                                <value><string>three</string></value>
                            </data>
                        </array></value>
                    </param>
                    <param>
                        <value><struct>
                            <member>
                                <name>One</name>
                                <value><boolean>true</boolean></value>
                            </member>
                            <member>
                                <name>Two</name>
                                <value><int>2</int></value>
                            </member>
                            <member>
                                <name>Three</name>
                                <value><string>three</string></value>
                            </member>
                        </struct></value>
                    </param>
                </params>
            </methodCall>";

        let call = match Method::from_bytes(b).unwrap() {
            Method::Call(call) => call,
            Method::Response(_) => panic!("Call parsed as response!"),
        };
        assert_eq!(call.name, "TestMethod");
        assert_eq!(call.params.len(), 5);
        assert_eq!(call.params[0], Value::String("test".to_owned()));
        assert_eq!(call.params[1], Value::Int(7357));
        assert_eq!(call.params[2], Value::Bool(true));
        if let Value::Array(array) = &call.params[3] {
            assert_eq!(array.len(), 3);
            assert_eq!(array[0], Value::String("one".to_owned()));
            assert_eq!(array[1], Value::String("two".to_owned()));
            assert_eq!(array[2], Value::String("three".to_owned()));
        } else {
            panic!("Fourth param was not array!");
        }
        if let Value::Struct(structt) = &call.params[4] {
            assert_eq!(structt.len(), 3);
            assert_eq!(structt["One"], Value::Bool(true));
            assert_eq!(structt["Two"], Value::Int(2));
            assert_eq!(structt["Three"], Value::String("three".to_owned()));
        } else {
            panic!("Fifth param was not array!");
        }
    }

    #[test]
    fn test_response_fault() {
        let b = b"<?xml version=\"1.0\"?>
            <methodResponse>
                <fault>
                    <value>
                        <struct>
                            <member>
                                <name>faultCode</name>
                                <value><int>1</int></value>
                            </member>
                            <member>
                                <name>faultString</name>
                                <value><string>Fault string.</string></value>
                            </member>
                        </struct>
                    </value>
                </fault>
            </methodResponse>";


        let response = match Method::from_bytes(b).unwrap() {
            Method::Response(response) => response,
            Method::Call(_) => panic!("Response parsed as call!"),
        };
        if let Response::Fault { code, string } = response {
            assert_eq!(code, 1);
            assert_eq!(string, "Fault string.");
        } else {
            panic!("Response was not fault!");
        }
    }

    #[test]
    fn test_response_success() {
        let b = b"<?xml version=\"1.0\"?>
            <methodResponse>
                <params>
                    <param>
                        <value><string>Response</string></value>
                    </param>
                </params>
            </methodResponse>";

        let response = match Method::from_bytes(b).unwrap() {
            Method::Response(response) => response,
            Method::Call(_) => panic!("Response parsed as call!"),
        };
        if let Response::Success { params } = response {
            assert_eq!(params.len(), 1);
            assert_eq!(params[0], Value::String("Response".to_owned()));
        } else {
            panic!("Response was not success!")
        }
    }
}
