use std::io;
use std::path::Path;

use kindred_hook::net::{LINK_CONFIG_KEY, NAME_CONFIG_KEY};
use kindred_launcher_core::GameProfile;
use toml::{Table, Value};

pub fn write_link(
    profile: &dyn GameProfile,
    game_dir: &Path,
    port: u16,
    name: &str,
) -> io::Result<()> {
    let path = game_dir.join(profile.link_files().config_file_name);
    let mut table = read_table(&path)?;
    table.insert(LINK_CONFIG_KEY.to_owned(), Value::Integer(i64::from(port)));
    table.insert(NAME_CONFIG_KEY.to_owned(), Value::String(name.to_owned()));
    std::fs::write(path, render(&table)?)
}

pub fn clear_link(profile: &dyn GameProfile, game_dir: &Path) -> io::Result<()> {
    let path = game_dir.join(profile.link_files().config_file_name);
    if !path.exists() {
        return Ok(());
    }
    let mut table = read_table(&path)?;
    table.remove(LINK_CONFIG_KEY);
    table.remove(NAME_CONFIG_KEY);
    if table.is_empty() {
        return std::fs::remove_file(path);
    }
    std::fs::write(path, render(&table)?)
}

fn read_table(path: &Path) -> io::Result<Table> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Table::new()),
        Err(error) => return Err(error),
    };
    toml::from_str(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn render(table: &Table) -> io::Result<String> {
    toml::to_string(table).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
