//! DWD: German Weather Warnings. sources.rs has what the functions ask for and their columns, and features.rs their
//! implementation.

mod features;
mod geometry;
mod http;
mod sources;
mod time;
mod value;

use features::Read;

dbdcx::export! {
    table "dwd_warnings" => Read<sources::Warnings>,
    table "dwd_pollen" => Read<sources::Pollen>,
    table "dwd_pollen_regions" => Read<sources::PollenRegions>,
    table "dwd_biowetter" => Read<sources::Biowetter>,
    table "dwd_biowetter_regions" => Read<sources::BiowetterRegions>,
}
