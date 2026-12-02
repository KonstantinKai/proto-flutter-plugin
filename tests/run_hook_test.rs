use proto_pdk_test_utils::*;

fn create_hook(args: &[&str]) -> RunHook {
    RunHook {
        context: PluginContext {
            proto_version: None,
            temp_dir: VirtualPath::new("/temp/flutter"),
            tool_dir: VirtualPath::new("/proto/tools/flutter/3.47.9"),
            version: VersionSpec::parse("3.47.9").unwrap(),
            working_dir: VirtualPath::new("/userhome/project"),
        },
        globals_dir: None,
        globals_prefix: None,
        passthrough_args: args.iter().map(|arg| arg.to_string()).collect(),
    }
}

async fn run_hook(args: &[&str]) -> Result<RunHookResult, String> {
    let sandbox = create_empty_proto_sandbox();
    let plugin = sandbox.create_plugin("flutter-test").await;

    plugin
        .tool
        .plugin
        .call_func_with(HookFunction::PreRun, create_hook(args))
        .await
        .map_err(|error| error.to_string())
}

mod flutter_tool {
    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn allows_run_without_args() {
        // Regression: bare `dart`/`flutter` pass an empty argument list.
        assert!(run_hook(&[]).await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn allows_non_channel_commands() {
        assert!(run_hook(&["--version"]).await.is_ok());
        assert!(run_hook(&["pub", "get"]).await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn allows_read_only_channel_commands() {
        assert!(run_hook(&["channel"]).await.is_ok());
        assert!(run_hook(&["channel", "--all"]).await.is_ok());
        assert!(run_hook(&["channel", "-a"]).await.is_ok());
        assert!(run_hook(&["channel", "--help"]).await.is_ok());
        assert!(run_hook(&["-v", "channel"]).await.is_ok());
        assert!(run_hook(&["--verbose", "channel", "--all"]).await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn allows_option_values_named_channel() {
        assert!(run_hook(&["-d", "channel", "run"]).await.is_ok());
        assert!(run_hook(&["-v"]).await.is_ok());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn blocks_channel_switching() {
        for args in [
            &["channel", "beta"][..],
            &["channel", "my-branch"][..],
            &["channel", "beta", "--cache-artifacts"][..],
            &["channel", "--cache-artifacts", "beta"][..],
            &["-v", "channel", "beta"][..],
            &["--suppress-analytics", "--verbose", "channel", "beta"][..],
            &["-d", "emulator-5554", "channel", "beta"][..],
            &["--device-id=emulator-5554", "channel", "beta"][..],
        ] {
            let error = run_hook(args).await.expect_err("should be blocked");

            assert!(
                error.contains("does not support channel switching"),
                "unexpected error for {args:?}: {error}"
            );
        }
    }
}
