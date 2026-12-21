# Application Configurator

This library simplifies the declaration and management of configurations using an easy-to-read, Kubernetes-like format. It supports dynamic changes and offers APIs for deploying configurations.

The library addresses the challenge of managing multiple complex configurations linked to various deployment scenarios while maintaining the same application logic.

Users can break down configurations into different profiles, store these profiles in respective directories, and specify the relevant combination of these directories during initialization.

Available for Python, Go and Rust.

## Features

- Readable declaration of configurations (in yaml).
- Support for templates in the declarations.
- Dynamic modification of configurations.
- Plugin APIs for configuration deployment.
- Self-explanatory usage through provided examples.

## Usage

### Sample Usage

Refer to the `py/src/scripts/sample_main.py` for an example of how to use this library

This sample focuses on logging configuration as an example.

### Rust

The crate is in `rs/`.  A configuration is a JSON tree
(`serde_json`); the functions registered with it are closures.

```rust
use apconf::{preprocessor, Config};
use serde_json::json;

let config = Config::builder("/app/config", &["base", "production"])
    .template_params(json!({"env": "prod"}))
    .preprocessor(preprocessor(
        |key| key.ends_with("_desc"),
        |key| key.trim_end_matches("_desc").to_string(),
        |value| value.clone(),
        false,
    ))
    .validator(|new, _old, _diff| new.contains_key("my_setting"))
    .deployer(|_new, _old, diff| {
        if diff.contains("logging_config") {
            // put the change into effect
        }
        Ok(())
    })
    .load()?;
println!("{}", config.config()["my_setting"]);
```

A deployer can also be added to a loaded configuration,
`add_deployer` (`Config.add_deployer` in Python): it runs at each
later apply or reload, not for the configuration already in effect.
A library that is handed a configuration adds the deployers for the
settings it applies live this way, so the application need not wire
them.

`make rs-check` formats, lints and tests the crate.  `make rs-parity
PYTHON=<interpreter>` reads profile directories with the Rust and the
Python reader and compares the two trees.

Where the Rust crate differs from the Python package:

- Files are read in the order of their paths.
- `apply` and `reload` return whether the validators accepted the
  configuration, with the errors of the deployers that failed.
- There is no logging deployer: `cc_plugins.apply_log` configures
  Python's `logging`.
- Plain scalars are resolved as PyYAML resolves them (`yes` and
  `off` are booleans, `017` is octal, a float has a dot), with two
  exceptions: an infinity or a NaN, and a timestamp, stay text.

### Example Test

Refer to `py/test/*.py`, `go/apconf/*_test.go` and `rs/tests/*.rs`

### Sample Config Snippets

```yaml
---
kind: Config
metadata:
  name: crawler_config
spec:
  num_workers: {{ num_workers }}
---
kind: Config
metadata:
  name: logging_config
spec:
  version: 1
  disable_existing_loggers: false
  formatters:
    standard:
      format: "%(threadName)s - %(name)s - %(levelname)s - %(funcName)s - %(message)s - %(asctime)s"
  handlers:
    console_handler:
      level: ERROR
      class: logging.StreamHandler
      formatter: standard
    file_handler:
      level: WARNING
      class: logging.handlers.RotatingFileHandler
      formatter: standard
      # log_path_desc will be normalized
      # and the key converted to "filename"
      # for compatibility with dictConfig
      log_path_desc: >-
        {{ project_root }}
        artifacts
        test
        log
        myapp.{{ proc_id }}.log
      maxBytes: 65536
      backupCount: 5000
      encoding: utf8
  loggers:
    "root":
      handlers:
        - file_handler
        - console_handler
      level: WARNING
```
