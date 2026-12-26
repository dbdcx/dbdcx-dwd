//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Date32Type, Float64Type, Int64Type, TimestampMicrosecondType};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL. Dates are days since 1970, and times microseconds.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                return "NULL".to_owned();
            }
            match column.data_type() {
                DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Date32 => column.as_primitive::<Date32Type>().value(row).to_string(),
                DataType::Timestamp(_, _) => column.as_primitive::<TimestampMicrosecondType>().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_dwd_warnings() {
    reads(
        "dwd_warnings",
        [],
        "https://maps.dwd.de/geoserver/dwd/ows",
        "dwd_warnings.json",
        &[
            ("area", &["Süderlügum", "Achtrup"]),
            ("warncell_id", &["801054131", "801054001"]),
            (
                "identifier",
                &[
                    "2.49.0.0.276.0.DWD.PVW.1798260060000.cd0e24c0-a4bb-4438-a95e-b11fad808f3c.DEU",
                    "2.49.0.0.276.0.DWD.PVW.1798260060000.cd0e24c0-a4bb-4438-a95e-b11fad808f3c.DEU",
                ],
            ),
            ("status", &["Actual", "Actual"]),
            ("message_type", &["Alert", "Alert"]),
            ("event", &["WINDBÖEN", "WINDBÖEN"]),
            ("event_group", &["WIND", "WIND"]),
            ("event_code", &["51", "51"]),
            ("response", &["Prepare", "Prepare"]),
            ("urgency", &["Immediate", "Immediate"]),
            ("severity", &["Minor", "Minor"]),
            ("certainty", &["Likely", "Likely"]),
            ("sent", &["1798260060000000", "1798260060000000"]),
            ("effective", &["1798260060000000", "1798260060000000"]),
            ("onset", &["1798279200000000", "1798279200000000"]),
            ("expires", &["1798304400000000", "1798304400000000"]),
            (
                "headline",
                &["Amtliche WARNUNG vor WINDBÖEN", "Amtliche WARNUNG vor WINDBÖEN"],
            ),
            (
                "parameter_name",
                &[
                    "wind direction;gusts;exposed gusts",
                    "wind direction;gusts;exposed gusts",
                ],
            ),
            (
                "parameter_value",
                &["south-west;<55 [km/h];<65 [km/h]", "south-west;<55 [km/h];<65 [km/h]"],
            ),
            ("altitude", &["0", "0"]),
            ("ceiling", &["9842.5197", "9842.5197"]),
            (
                "geometry",
                &[
                    "MULTIPOLYGON (((8.8813 54.8964, 8.8651 54.879, 8.8494 54.888, 8.8813 54.8964)))",
                    "MULTIPOLYGON (((9.0234 54.8148, 8.9807 54.7928, 8.9791 54.786, 9.0234 54.8148)))",
                ],
            ),
        ],
    );
}

#[test]
fn reads_dwd_pollen() {
    reads(
        "dwd_pollen",
        [],
        "https://maps.dwd.de/geoserver/dwd/ows",
        "dwd_pollen.json",
        &[
            ("region_id", &["122", "122"]),
            ("region", &["Donauniederungen", "Donauniederungen"]),
            ("forecast_date", &["20814", "20815"]),
            ("pollen", &["Beifuß", "Beifuß"]),
            ("level", &["0", "0"]),
            ("level_name", &["keine", "keine"]),
            ("sent", &["1798279083000000", "1798279083000000"]),
        ],
    );
}

#[test]
fn reads_dwd_pollen_regions() {
    reads(
        "dwd_pollen_regions",
        [],
        "https://maps.dwd.de/geoserver/dwd/ows",
        "dwd_pollen_regions.json",
        &[
            ("region_id", &["11", "11"]),
            ("region", &["Inseln und Marschen", "Inseln und Marschen"]),
            (
                "geometry",
                &[
                    "POLYGON ((8.3878 54.628, 8.386 54.6283, 8.3849 54.6287, 8.3878 54.628))",
                    "POLYGON ((8.6323 54.637, 8.6311 54.6384, 8.6427 54.6389, 8.6323 54.637))",
                ],
            ),
        ],
    );
}

#[test]
fn reads_dwd_biowetter() {
    reads(
        "dwd_biowetter",
        [],
        "https://maps.dwd.de/geoserver/dwd/ows",
        "dwd_biowetter.json",
        &[
            ("region_id", &["6", "7"]),
            (
                "region",
                &[
                    "Südliches Sachsen-Anhalt, Thüringen, Sachsen",
                    "Hessen, Rheinland-Pfalz, Saarland",
                ],
            ),
            ("forecast_date", &["20813", "20813"]),
            ("forecast_time", &["0", "0"]),
            (
                "effect",
                &[
                    "Herz- und Kreislaufgeschehen (hypotone Form)",
                    "Herz- und Kreislaufgeschehen (hypotone Form)",
                ],
            ),
            ("level", &["1", "1"]),
            ("level_name", &["kein Einfluss", "kein Einfluss"]),
            ("sent", &["1798192682000000", "1798192682000000"]),
        ],
    );
}

#[test]
fn reads_dwd_biowetter_regions() {
    reads(
        "dwd_biowetter_regions",
        [],
        "https://maps.dwd.de/geoserver/dwd/ows",
        "dwd_biowetter_regions.json",
        &[
            ("region_id", &["8", "10"]),
            ("region", &["Baden", "Niederbayern, Oberpfalz, östliches Oberfranken"]),
            (
                "geometry",
                &[
                    "MULTIPOLYGON (((9.2022 47.7045, 9.2022 47.7048, 9.2018 47.7057, 9.2022 47.7045)))",
                    "MULTIPOLYGON (((11.811 49.9518, 11.8104 49.9529, 11.8084 49.954, 11.811 49.9518)))",
                ],
            ),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("dwd_warnings.json")),
    });
    run("dwd_warnings", [], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("dwd_warnings", [], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("dwd_warnings", [], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}

#[test]
fn warnings_have_a_layer_per_level() {
    for (level, name) in [
        (Argument::Null, "Landkreise"),
        (text("municipality"), "Gemeinden"),
        (text("coast"), "Kueste"),
        (text("lake"), "Binnenseen"),
    ] {
        let source = Source::new(|_, _| respond(200, file("dwd_warnings.json")));
        run("dwd_warnings", [level], &source).unwrap();
        let url = &source.requests.borrow()[0].url;
        assert!(url.contains(&format!("typeNames=dwd%3AWarnungen_{name}&")), "{url}");
        assert!(!url.contains("propertyName"), "{url}");
    }
    let source = Source::new(|_, _| respond(200, ""));
    assert!(error("dwd_warnings", [text("state")], &source).contains("not 'state'"));
    assert!(source.requests.borrow().is_empty());
}

#[test]
fn forecasts_are_read_without_their_areas() {
    let source = Source::new(|_, _| respond(200, file("dwd_pollen.json")));
    run("dwd_pollen", [], &source).unwrap();
    let url = &source.requests.borrow()[0].url;
    assert!(url.contains("&propertyName=GF%2CGEN%2CFORECAST_DATE%2C"), "{url}");
}

#[test]
fn errors_of_the_server_are_xml() {
    let source = Source::new(|_, _| respond(200, "<ows:ExceptionReport>no layer"));
    assert!(error("dwd_warnings", [], &source).contains("no layer"));
}
