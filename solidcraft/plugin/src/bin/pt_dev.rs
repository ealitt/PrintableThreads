//! Developer tool. `pt-dev manifest` prints plugin.json. `pt-dev script '<create params>'`
//! records the commands Create would send, as a `solidcraft-cli run` script.

use printable_threads::error::{Host, Result};
use serde_json::{Value, json};

#[derive(Default)]
struct Recorder {
    steps: Vec<Value>,
    lines: u32,
}

impl Host for Recorder {
    fn run(&mut self, command: &str, args: Value) -> Result<Value> {
        let reply = match command {
            "parameters.list" => json!({"parameters": []}),
            "storage.get" => return Ok(json!({})),
            "storage.patch" | "inspect.measure" | "view.fit" | "timeline.group" => {
                return Ok(json!({}));
            }
            "sketch.line" => {
                let n = args["points"].as_array().map_or(0, |p| p.len()) as u32;
                let curves: Vec<String> = (1..=n).map(|i| format!("l{}", self.lines + i)).collect();
                self.lines += n;
                json!({"created": {"curves": curves}})
            }
            "sketch.create" => {
                self.lines = 0;
                json!({})
            }
            _ => {
                json!({"created_bodies": args.get("body_name").map(|b| vec![b.clone()]).unwrap_or_default(),
                         "name": args.get("name")})
            }
        };
        self.steps.push(json!({"command": command, "params": args}));
        Ok(reply)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("manifest") => {
            // --no-panel: the SolidCraft 0.47 package, without the docked panel.
            let panel = !args.iter().any(|a| a == "--no-panel");
            let m = printable_threads::manifest::manifest(panel);
            println!("{}", serde_json::to_string_pretty(&m).unwrap())
        }
        Some("script") => {
            let params: Value = serde_json::from_str(args.get(2).map_or("{}", String::as_str))
                .expect("params JSON");
            let mut r = Recorder::default();
            match printable_threads::ops::create(&mut r, &params) {
                Ok(_) => println!("{}", serde_json::to_string_pretty(&r.steps).unwrap()),
                Err(e) => {
                    eprintln!("{e:?}");
                    std::process::exit(1)
                }
            }
        }
        _ => {
            eprintln!("usage: pt-dev manifest | pt-dev script '<create params JSON>'");
            std::process::exit(2)
        }
    }
}
