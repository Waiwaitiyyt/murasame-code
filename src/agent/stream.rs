use super::*;
use std::collections::BTreeMap;
use std::io::BufRead;

#[derive(Default)]
struct Call {
    id: String,
    name: String,
    arguments: String,
    input: Value,
}

pub(super) fn read(
    reader: impl BufRead,
    claude: bool,
    stop: &AtomicBool,
    report: &mut impl FnMut(Progress),
) -> Result<Value> {
    let mut text = String::new();
    let mut calls = BTreeMap::<u64, Call>::new();
    let mut usage = json!({});
    let mut done = false;
    for line in reader.lines() {
        ensure!(!stop.load(Ordering::Relaxed), "已停止");
        let line = line?;
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            continue;
        };
        if data == "[DONE]" {
            done = true;
            break;
        }
        if data.is_empty() {
            continue;
        }
        let part: Value = serde_json::from_str(data)?;
        if let Some(err) = part["error"]["message"].as_str() {
            bail!("{}", err)
        }
        let delta = if claude {
            let pos = part["index"].as_u64().unwrap_or(0);
            match part["type"].as_str() {
                Some("message_start") => usage = part["message"]["usage"].clone(),
                Some("message_delta") => {
                    if let Some(n) = part["usage"]["output_tokens"].as_u64() {
                        usage["output_tokens"] = json!(n);
                    }
                }
                Some("message_stop") => {
                    done = true;
                    break;
                }
                Some("content_block_start") if part["content_block"]["type"] == "tool_use" => {
                    let tool = &part["content_block"];
                    let call = calls.entry(pos).or_default();
                    call.name = tool["name"].as_str().context("工具名缺失")?.into();
                    call.id = tool["id"].as_str().context("工具 ID 缺失")?.into();
                    call.input = tool["input"].clone();
                }
                Some("content_block_delta") => {
                    if let Some(s) = part["delta"]["partial_json"].as_str() {
                        calls.entry(pos).or_default().arguments.push_str(s);
                    }
                }
                _ => {}
            }
            part["delta"]["text"].as_str()
        } else {
            if part["usage"].is_object() {
                usage = part["usage"].clone();
            }
            let d = &part["choices"][0]["delta"];
            if let Some(items) = d["tool_calls"].as_array() {
                for tool in items {
                    let call = calls
                        .entry(tool["index"].as_u64().unwrap_or(0))
                        .or_default();
                    call.id.push_str(tool["id"].as_str().unwrap_or(""));
                    call.name
                        .push_str(tool["function"]["name"].as_str().unwrap_or(""));
                    call.arguments
                        .push_str(tool["function"]["arguments"].as_str().unwrap_or(""));
                }
            }
            d["content"].as_str()
        };
        if let Some(t) = delta {
            text.push_str(t);
            report(Progress::Delta(t.to_owned()));
        }
    }
    ensure!(done, "模型连接提前结束，未执行未完成的工具请求");
    let mut items = vec![];
    for (_, call) in calls {
        ensure!(
            !call.id.is_empty() && !call.name.is_empty(),
            "工具请求不完整"
        );
        if claude {
            let input = if call.arguments.is_empty() {
                call.input
            } else {
                serde_json::from_str(&call.arguments)?
            };
            items.push(json!({"type":"tool_use","id":call.id,"name":call.name,"input":input}));
        } else {
            items.push(json!({"type":"function","id":call.id,"function":{"name":call.name,"arguments":call.arguments}}));
        }
    }
    if claude {
        if !text.is_empty() {
            items.insert(0, json!({"type":"text","text":text}));
        }
        Ok(json!({"content":items,"usage":usage}))
    } else {
        Ok(
            json!({"choices":[{"message":{"role":"assistant","content":text,"tool_calls":items}}],"usage":usage}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragmented_arguments() -> Result<()> {
        let stop = AtomicBool::new(false);
        for claude in [false, true] {
            let mut raw = String::new();
            let mut event = |data: Value| raw.push_str(&format!("data: {data}\n\n"));
            if claude {
                event(
                    json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"id","name":"glob"}}),
                );
            }
            for (i, part) in ["{\"pattern\":", "\"*\"}"].iter().enumerate() {
                if claude {
                    event(
                        json!({"type":"content_block_delta","index":1,"delta":{"partial_json":part}}),
                    );
                } else {
                    event(
                        json!({"choices":[{"delta":{"tool_calls":[{"index":0,"id":if i==0{"id"}else{""},"function":{"name":if i==0{"glob"}else{""},"arguments":part}}]}}]}),
                    );
                }
            }
            assert!(read(raw.as_bytes(), claude, &stop, &mut |_| {}).is_err());
            raw.push_str(if claude {
                "data: {\"type\":\"message_stop\"}\n"
            } else {
                "data: [DONE]\n"
            });
            let (_, _, tools) = parse(read(raw.as_bytes(), claude, &stop, &mut |_| {})?, claude)?;
            assert_eq!(tools[0]["input"]["pattern"], "*");
        }
        Ok(())
    }
}
