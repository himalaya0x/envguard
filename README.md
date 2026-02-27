# envguard

Validate environment variables against a schema before your app starts. Catch missing or malformed config at boot, not at runtime.

## Install

```bash
cargo install envguard
```

## Usage

Define a schema in `envguard.toml`:

```toml
[vars.DATABASE_URL]
required = true
pattern = "^postgres://"

[vars.PORT]
required = true
type = "integer"
default = "8080"

[vars.LOG_LEVEL]
required = false
values = ["debug", "info", "warn", "error"]
default = "info"

[vars.API_KEY]
required = true
min_length = 32
```

Then run:

```bash
# Validate current environment
envguard check

# Validate and export defaults
eval $(envguard export)

# Validate a specific .env file
envguard check --env .env.production

# Generate a template .env from schema
envguard init > .env.example
```

## Output

```
$ envguard check

  DATABASE_URL    ✓  set (postgres://...)
  PORT            ✓  set (8080)
  LOG_LEVEL       ✓  default (info)
  API_KEY         ✗  MISSING (required, min 32 chars)

  Result: 1 error(s) found
```

## Schema Options

| Field | Description |
|-------|-------------|
| `required` | Must be set (default: false) |
| `type` | Expected type: `string`, `integer`, `float`, `bool`, `url` |
| `default` | Default value if not set |
| `pattern` | Regex pattern the value must match |
| `values` | Allowed values (enum) |
| `min_length` | Minimum string length |
| `max_length` | Maximum string length |

## License

MIT
