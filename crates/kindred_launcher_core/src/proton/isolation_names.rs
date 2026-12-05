use std::net::IpAddr;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameMap {
    rules: Vec<(String, IpAddr)>,
}

impl NameMap {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut rules = Vec::new();
        for entry in text.split([',', ';']).flat_map(str::split_whitespace) {
            let (pattern, address) = entry
                .split_once('=')
                .ok_or_else(|| format!("name map entry `{entry}` is not name=address"))?;
            let address: IpAddr = address
                .parse()
                .map_err(|_| format!("`{address}` in the name map is not an IP address"))?;
            if !address.is_loopback() {
                return Err(format!(
                    "`{address}` in the name map is not a loopback address"
                ));
            }
            rules.push((pattern.to_ascii_lowercase(), address));
        }
        Ok(Self { rules })
    }

    pub fn specs(&self) -> Vec<String> {
        self.rules
            .iter()
            .map(|(pattern, address)| format!("{pattern}={address}"))
            .collect()
    }

    pub fn lookup(&self, name: &str) -> Vec<IpAddr> {
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        self.rules
            .iter()
            .filter(|(pattern, _)| matches_pattern(pattern, &name))
            .map(|(_, address)| *address)
            .collect()
    }
}

fn matches_pattern(pattern: &str, name: &str) -> bool {
    match pattern.strip_prefix("*.") {
        Some(suffix) => name
            .strip_suffix(suffix)
            .is_some_and(|front| front.ends_with('.')),
        None => pattern == name,
    }
}
