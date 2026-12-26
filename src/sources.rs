//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::features::Source;
use crate::http::Url;
use crate::value::{Column, Type};

/// The features of a layer. Without a column for them, their geometries are left out.
fn layer(name: &str, columns: &[Column]) -> Url {
    let url = Url::new("https://maps.dwd.de/geoserver/dwd/ows")
        .with("service", "WFS")
        .with("version", "2.0.0")
        .with("request", "GetFeature")
        .with("typeNames", format!("dwd:{name}"))
        .with("outputFormat", "application/json")
        .with("srsName", "EPSG:4326");
    if columns.iter().any(|(_, _, kind)| *kind == Type::Geometry) {
        return url;
    }
    let properties: Vec<_> = columns.iter().map(|(_, property, _)| *property).collect();
    url.with("propertyName", properties.join(","))
}

/// Current weather warnings and their areas
pub struct Warnings;

impl Source for Warnings {
    const COLUMNS: &'static [Column] = &[
        ("area", "AREADESC", Type::Varchar),
        ("warncell_id", "WARNCELLID|GC_WARNCELLID", Type::BigInt),
        ("identifier", "IDENTIFIER", Type::Varchar),
        ("status", "STATUS", Type::Varchar),
        ("message_type", "MSGTYPE", Type::Varchar),
        ("event", "EVENT", Type::Varchar),
        ("event_group", "EC_GROUP", Type::Varchar),
        ("event_code", "EC_II", Type::BigInt),
        ("response", "RESPONSETYPE", Type::Varchar),
        ("urgency", "URGENCY", Type::Varchar),
        ("severity", "SEVERITY", Type::Varchar),
        ("certainty", "CERTAINTY", Type::Varchar),
        ("sent", "SENT", Type::Timestamp),
        ("effective", "EFFECTIVE", Type::Timestamp),
        ("onset", "ONSET", Type::Timestamp),
        ("expires", "EXPIRES", Type::Timestamp),
        ("headline", "HEADLINE", Type::Varchar),
        ("description", "DESCRIPTION", Type::Varchar),
        ("instruction", "INSTRUCTION", Type::Varchar),
        ("parameter_name", "PARAMETERNAME", Type::Varchar),
        ("parameter_value", "PARAMETERVALUE", Type::Varchar),
        ("altitude", "ALTITUDE", Type::Double),
        ("ceiling", "CEILING", Type::Double),
        ("geometry", "", Type::Geometry),
    ];

    fn url(call: &Metadata) -> Result<Url, Error> {
        let name = match call.optional_string_argument(0)?.as_deref() {
            Some("municipality") => "Warnungen_Gemeinden",
            None | Some("district") => "Warnungen_Landkreise",
            Some("coast") => "Warnungen_Kueste",
            Some("lake") => "Warnungen_Binnenseen",
            Some(level) => {
                return Err(Error::new(format!(
                    "level must be municipality, district, coast or lake, not '{level}'"
                )));
            }
        };
        Ok(layer(name, Self::COLUMNS))
    }
}

/// Forecast of the pollen in the air by region, plant and day
pub struct Pollen;

impl Source for Pollen {
    const COLUMNS: &'static [Column] = &[
        ("region_id", "GF", Type::BigInt),
        ("region", "GEN", Type::Varchar),
        ("forecast_date", "FORECAST_DATE", Type::Date),
        ("pollen", "PARAMETER_NAME", Type::Varchar),
        ("level", "POLLENINT", Type::BigInt),
        ("level_name", "PARAMETER_VALUE", Type::Varchar),
        ("sent", "SYSTEM_DATE", Type::Timestamp),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("Pollenflug", Self::COLUMNS))
    }
}

/// Areas of the regions of the pollen forecast
pub struct PollenRegions;

impl Source for PollenRegions {
    const COLUMNS: &'static [Column] = &[
        ("region_id", "GF", Type::BigInt),
        ("region", "GEN", Type::Varchar),
        ("geometry", "", Type::Geometry),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("Pollenfluggebiete", Self::COLUMNS))
    }
}

/// Forecast of the effects of the weather on health by region
pub struct Biowetter;

impl Source for Biowetter {
    const COLUMNS: &'static [Column] = &[
        ("region_id", "GF", Type::BigInt),
        ("region", "GEN", Type::Varchar),
        ("forecast_date", "FORECAST_DATE", Type::Date),
        ("forecast_time", "FORECAST_TIME", Type::BigInt),
        ("effect", "PARAMETER_NAME", Type::Varchar),
        ("level", "BIOWETTERINT", Type::BigInt),
        ("level_name", "PARAMETER_VALUE", Type::Varchar),
        ("sent", "SYSTEM_DATE", Type::Timestamp),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("Biowettervorhersage", Self::COLUMNS))
    }
}

/// Areas of the regions of the health forecast
pub struct BiowetterRegions;

impl Source for BiowetterRegions {
    const COLUMNS: &'static [Column] = &[
        ("region_id", "GF", Type::BigInt),
        ("region", "GEN", Type::Varchar),
        ("geometry", "", Type::Geometry),
    ];

    fn url(_: &Metadata) -> Result<Url, Error> {
        Ok(layer("Biowettergebiete", Self::COLUMNS))
    }
}
