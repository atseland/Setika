//! Filer og lagring: `.skcas`-dokumentet, appens filer og sikkerhetskopier, innstillingsmappen,
//! eldre filformater og tråd-hjelperen for filarbeid, samt `Host` (appen rundt dokumentet).

pub(crate) mod appdata;
pub(crate) mod backup;
pub(crate) mod deep;
pub(crate) mod document;
pub(crate) mod files;
pub(crate) mod host;
pub(crate) mod legacy_exponents;
pub(crate) mod legacy_names;
pub(crate) mod preserved;
