# dwd

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The weather warnings of the Deutscher Wetterdienst
with their areas, and its forecasts of pollen and of the effects of the weather on health.

| Function | |
| --- | --- |
| [`dwd_warnings`](#dwd_warnings) | Current weather warnings and their areas |
| [`dwd_pollen`](#dwd_pollen) | Forecast of the pollen in the air by region, plant and day |
| [`dwd_pollen_regions`](#dwd_pollen_regions) | Areas of the regions of the pollen forecast |
| [`dwd_biowetter`](#dwd_biowetter) | Forecast of the effects of the weather on health by region |
| [`dwd_biowetter_regions`](#dwd_biowetter_regions) | Areas of the regions of the health forecast |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://maps.dwd.de`. The source allows requests from other origins
(CORS), so browsers can read it, and needs no key.

## Functions

### dwd_warnings

`dwd_warnings(level => …)`: Current weather warnings and their areas.

```sql
SELECT * FROM dwd_warnings() LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `level` | varchar | district | what the areas are: `municipality`, `district`, `coast` or `lake` |

| Column | Type | |
| --- | --- | --- |
| `area` | varchar | Name of the area. |
| `warncell_id` | bigint | Id of the area at the DWD. |
| `identifier` | varchar | Id of the warning. |
| `status` | varchar | Actual, or Test. |
| `message_type` | varchar | Alert, Update or Cancel. |
| `event` | varchar | What the warning is about, e.g. WINDBÖEN. |
| `event_group` | varchar | Group of the event, e.g. WIND. |
| `event_code` | bigint | Number of the event. |
| `response` | varchar | Recommended response, e.g. Prepare. |
| `urgency` | varchar | Immediate, or Future for advance information. |
| `severity` | varchar | Minor, Moderate, Severe or Extreme. |
| `certainty` | varchar | Likely, or Observed. |
| `sent` | timestamp with time zone | When the warning was sent. |
| `effective` | timestamp with time zone | When the warning became effective. |
| `onset` | timestamp with time zone | When the event begins. |
| `expires` | timestamp with time zone | When the event ends. |
| `headline` | varchar | Headline, in German. |
| `description` | varchar | Description, in German. |
| `instruction` | varchar | What to do, in German. |
| `parameter_name` | varchar | Names of the parameters of the event, separated by commas or semicolons. |
| `parameter_value` | varchar | Their values. |
| `altitude` | double | Altitude from which the warning applies, feet. |
| `ceiling` | double | Altitude up to which it applies, feet. |
| `geometry` | varchar | The area as WKT, longitude and latitude (WGS84). |

### dwd_pollen

`dwd_pollen()`: Forecast of the pollen in the air by region, plant and day.

```sql
SELECT * FROM dwd_pollen() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `region_id` | bigint | Id of the region, the same as in `dwd_pollen_regions`. |
| `region` | varchar | Name of the region. |
| `forecast_date` | date | Day of the forecast. |
| `pollen` | varchar | The plant, in German, e.g. Birke. |
| `level` | bigint | Number of the level; `level_name` says what it means. |
| `level_name` | varchar | The load, in German, e.g. keine. |
| `sent` | timestamp with time zone | When the forecast was made. |

### dwd_pollen_regions

`dwd_pollen_regions()`: Areas of the regions of the pollen forecast.

```sql
SELECT * FROM dwd_pollen_regions() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `region_id` | bigint | Id of the region. A region can have several rows, one per area. |
| `region` | varchar | Name of the region. |
| `geometry` | varchar | The area as WKT, longitude and latitude (WGS84). |

### dwd_biowetter

`dwd_biowetter()`: Forecast of the effects of the weather on health by region.

```sql
SELECT * FROM dwd_biowetter() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `region_id` | bigint | Id of the region, the same as in `dwd_biowetter_regions`. |
| `region` | varchar | Name of the region. |
| `forecast_date` | date | Day of the forecast. |
| `forecast_time` | bigint | Part of the day. |
| `effect` | varchar | The complaint, in German. |
| `level` | bigint | Number of the level; `level_name` says what it means. |
| `level_name` | varchar | The risk, in German, e.g. geringe Gefährdung. |
| `sent` | timestamp with time zone | When the forecast was made. |

### dwd_biowetter_regions

`dwd_biowetter_regions()`: Areas of the regions of the health forecast.

```sql
SELECT * FROM dwd_biowetter_regions() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `region_id` | bigint | Id of the region. A region can have several rows, one per area. |
| `region` | varchar | Name of the region. |
| `geometry` | varchar | The area as WKT, longitude and latitude (WGS84). |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all features of a layer. The forecasts are read without their areas, which would be most of the
answer; the areas have functions of their own. Features are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:dwd` builds `bazel-bin/dwd.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The data:

| Source | License | Attribution |
| --- | --- | --- |
| [DWD GeoServer](https://maps.dwd.de/) | CC BY 4.0 | Source: Deutscher Wetterdienst |
