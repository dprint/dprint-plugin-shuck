extern crate dprint_development;
extern crate dprint_plugin_shuck;

use std::path::PathBuf;
use std::sync::Arc;

use dprint_core::configuration::*;
use dprint_development::*;
use dprint_plugin_shuck::configuration::Configuration;
use dprint_plugin_shuck::configuration::Dialect;
use dprint_plugin_shuck::configuration::resolve_config;
use dprint_plugin_shuck::*;

#[test]
fn test_specs() {
  let global_config = GlobalConfiguration::default();

  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.sh",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    {
      let global_config = global_config.clone();
      Arc::new(move |file_path, file_text, range, spec_config| {
        let spec_config: ConfigKeyMap = serde_json::from_value(spec_config.clone().into()).unwrap();
        let config_result = resolve_config(spec_config, &global_config);
        ensure_no_diagnostics(&config_result.diagnostics);

        match range {
          Some(range) => format_text_range(file_path, file_text, range, &config_result.config),
          None => format_text(file_path, file_text, &config_result.config),
        }
        .map_err(|err| err.into())
      })
    },
    Arc::new(move |_file_path, _file_text, _spec_config| panic!("Plugin does not support dprint-core tracing.")),
  )
}

#[test]
fn should_have_schema_defaults_matching_resolved_config() {
  let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
  let properties = schema["properties"].as_object().unwrap();
  let config = serde_json::to_value(default_config()).unwrap();
  let config = config.as_object().unwrap();
  assert_eq!(properties.len(), config.len());
  for (key, value) in config {
    assert_eq!(&properties[key]["default"], value, "default of {key}");
  }
}

#[test]
fn should_use_global_config() {
  let global_config = GlobalConfiguration {
    indent_width: Some(4),
    use_tabs: Some(false),
    ..Default::default()
  };
  let result = resolve_config(Default::default(), &global_config);
  assert!(result.diagnostics.is_empty());
  assert_eq!(result.config.indent_width, 4);
  assert!(!result.config.use_tabs);
}

#[test]
fn should_parse_dialect() {
  assert_eq!("auto".parse::<Dialect>(), Ok(Dialect::Auto));
  assert_eq!("bash".parse::<Dialect>(), Ok(Dialect::Bash));
  assert_eq!("posix".parse::<Dialect>(), Ok(Dialect::Posix));
  assert_eq!("sh".parse::<Dialect>(), Ok(Dialect::Posix));
  assert_eq!("dash".parse::<Dialect>(), Ok(Dialect::Posix));
  assert_eq!("ksh".parse::<Dialect>(), Ok(Dialect::Posix));
  assert_eq!("mksh".parse::<Dialect>(), Ok(Dialect::Mksh));
  assert_eq!("zsh".parse::<Dialect>(), Ok(Dialect::Zsh));
  assert!("unknown".parse::<Dialect>().is_err());
}

#[test]
fn should_fail_on_bash_syntax_in_posix_sh_file() {
  // in the default auto mode, a .sh file without a shebang is parsed as posix, which doesn't support `[[ ]]`
  let result = format_text(
    &PathBuf::from("./file.sh"),
    "if [[ 1 -eq 1 ]]; then\necho foo\nfi\n",
    &default_config(),
  );
  assert!(result.unwrap_err().to_string().starts_with("Formatting failed: "));
}

#[test]
fn should_fail_on_bats_test_blocks() {
  // This is why `.bats` files aren't matched. When it starts passing, match them again.
  let result = format_text(
    &PathBuf::from("./file.bats"),
    "@test \"addition\" {\n  run echo 2\n}\n",
    &default_config(),
  );
  assert!(result.unwrap_err().to_string().starts_with("Formatting failed: "));
}

#[test]
fn should_report_parse_error_once() {
  let err = format_text(&PathBuf::from("./file.sh"), "echo $(\n", &default_config()).unwrap_err();
  let FormatError::Shuck(parse_error) = &err else {
    panic!("unexpected error: {err:?}");
  };
  // built from shuck-formatter's error so that a change to its wording doesn't fail this
  assert_eq!(err.to_string(), format!("Formatting failed: {parse_error}"));
  // dprint writes an error's sources after its message, which already has the parse error
  assert!(std::error::Error::source(&err).is_none());
}

#[test]
fn should_format_range() {
  let result = format_text_range(
    &PathBuf::from("./file.sh"),
    "echo   one\necho   two\n",
    11..22,
    &default_config(),
  )
  .unwrap();
  assert_eq!(result.unwrap(), "echo   one\necho two\n");
}

#[test]
fn should_format_range_with_unrelated_syntax_error() {
  let result = format_text_range(
    &PathBuf::from("./file.sh"),
    "echo   one\nif true; then\n",
    0..9,
    &default_config(),
  )
  .unwrap();
  assert_eq!(result.unwrap(), "echo one\nif true; then\n");
}

#[test]
fn should_not_change_formatted_range() {
  let result = format_text_range(
    &PathBuf::from("./file.sh"),
    "echo one\necho two\n",
    0..8,
    &default_config(),
  )
  .unwrap();
  assert_eq!(result, None);
}

#[test]
fn should_not_change_range_out_of_bounds() {
  let result = format_text_range(&PathBuf::from("./file.sh"), "echo hello\n", 100..200, &default_config()).unwrap();
  assert_eq!(result, None);
}

#[test]
fn should_not_change_range_in_incomplete_statement() {
  let result = format_text_range(&PathBuf::from("./file.sh"), "if then\n", 0..5, &default_config()).unwrap();
  assert_eq!(result, None);
}

#[test]
fn should_format_crlf_text() {
  let input = "if true; then\r\necho   a\r\nfi\r\n";
  let path = PathBuf::from("./file.sh");
  let mut config = default_config();
  assert_eq!(
    format_text(&path, input, &config).unwrap().unwrap(),
    "if true; then\n\techo a\nfi\n"
  );
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  assert_eq!(
    format_text(&path, input, &config).unwrap().unwrap(),
    "if true; then\r\n\techo a\r\nfi\r\n"
  );
  config.new_line_kind = NewLineKind::Auto;
  assert_eq!(
    format_text(&path, input, &config).unwrap().unwrap(),
    "if true; then\r\n\techo a\r\nfi\r\n"
  );
  assert_eq!(
    format_text(&path, "if true; then\r\n\techo a\r\nfi\r\n", &config).unwrap(),
    None
  );
}

#[test]
fn should_keep_crlf_in_heredoc_as_newline_kind() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  let input = "cat <<EOF\r\n  x\r\nEOF\r\n";
  assert_eq!(format_text(&PathBuf::from("./file.sh"), input, &config).unwrap(), None);
}

#[test]
fn should_format_range_in_crlf_text() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  let result = format_text_range(
    &PathBuf::from("./file.sh"),
    "echo   one\r\necho   two\r\n",
    12..24,
    &config,
  )
  .unwrap();
  assert_eq!(result.unwrap(), "echo   one\r\necho two\r\n");
}

#[test]
fn should_use_global_new_line_kind() {
  let global_config = GlobalConfiguration {
    new_line_kind: Some(NewLineKind::CarriageReturnLineFeed),
    ..Default::default()
  };
  let result = resolve_config(Default::default(), &global_config);
  assert!(result.diagnostics.is_empty());
  assert_eq!(result.config.new_line_kind, NewLineKind::CarriageReturnLineFeed);
}

fn default_config() -> Configuration {
  resolve_config(Default::default(), &GlobalConfiguration::default()).config
}
