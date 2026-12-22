//! CLI からの要求（asterism-protocol）を core の呼び出しに変える。

use asterism_core::core::Core;
use asterism_protocol::message::{Request, Response, VERSION};

pub fn handle(core: &Core, request: Request) -> Response {
    match request {
        Request::Hello => Response::Hello { app: "asterism".into(), protocol: VERSION },
        Request::Commands => Response::Commands { commands: core.specs() },
        Request::Run { command, args } => match core.run(&command, args) {
            Ok(value) => Response::Ok { value },
            Err(error) => Response::CommandFailed { error },
        },
    }
}

#[cfg(test)]
mod tests {
    use asterism_kernel::error::ErrorCode;
    use serde_json::json;

    use super::*;

    #[test]
    fn requests_reach_core_and_failures_stay_command_failures() {
        let core = Core::new();
        assert!(matches!(handle(&core, Request::Hello), Response::Hello { protocol: VERSION, .. }));
        let Response::Commands { commands } = handle(&core, Request::Commands) else { panic!("commands") };
        assert!(commands.iter().any(|c| c.id == "task.markDone"));
        core.run("project.add", json!({"root": "/w/web-app"})).unwrap();
        let add =
            Request::Run { command: "task.add".into(), args: json!({"project": "web-app", "title": "Fix login"}) };
        assert_eq!(
            handle(&core, add),
            Response::Ok { value: json!({"id": "web-app/fix-login", "project": "web-app", "title": "Fix login"}) }
        );
        let Response::CommandFailed { error } =
            handle(&core, Request::Run { command: "nope.x".into(), args: json!({}) })
        else {
            panic!("失敗はコマンドの失敗として返す")
        };
        assert_eq!(error.code, ErrorCode::NotFound);
    }
}
