<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>DWD: German Weather Warnings</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The weather warnings of the Deutscher Wetterdienst
with their areas, and its forecasts of pollen and of the effects of the weather on health. [More](docs/dwd.md).

```sql
SELECT * FROM dwd_warnings() LIMIT 10
```

```sh
bazel build //:dwd   # bazel-bin/dwd.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
