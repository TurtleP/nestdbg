use std::{collections::BTreeMap, net::Ipv4Addr};

const MIN_NAME_WIDTH: usize = 16;

pub fn print_targets(connections: &BTreeMap<String, Ipv4Addr>) {
    let name_width = connections
        .keys()
        .map(String::len)
        .max()
        .unwrap_or("Name".len())
        .max("Name".len() + 2)
        .max(MIN_NAME_WIDTH);

    println!("{:<name_width$}Address", "Name");
    for (name, address) in connections {
        println!("{name:<name_width$}{address}");
    }
}
