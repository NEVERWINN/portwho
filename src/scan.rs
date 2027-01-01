use crate::{Args, Protocol};
use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use serde::Serialize;
use std::{error::Error, net::IpAddr};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Row {
    pub port: u16,
    pub protocol: Protocol,
    pub address: IpAddr,
    pub pid: Option<u32>,
    pub process: Option<String>,
    pub path: Option<String>,
    pub parent_pid: Option<u32>,
    pub parent: Option<String>,
}

pub fn snapshot(args: &Args) -> Result<Vec<Row>, Box<dyn Error>> {
    let protocols = match args.protocol {
        Some(Protocol::Tcp) => ProtocolFlags::TCP,
        Some(Protocol::Udp) => ProtocolFlags::UDP,
        None => ProtocolFlags::TCP | ProtocolFlags::UDP,
    };
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        protocols,
    )?;
    let mut endpoints = Vec::new();
    for socket in sockets {
        let (protocol, address, port) = match socket.protocol_socket_info {
            ProtocolSocketInfo::Tcp(t) if t.state == TcpState::Listen => {
                (Protocol::Tcp, t.local_addr, t.local_port)
            }
            ProtocolSocketInfo::Udp(u) => (Protocol::Udp, u.local_addr, u.local_port),
            _ => continue,
        };
        if port == 0 || args.port.is_some_and(|p| p != port) {
            continue;
        }
        // Keep sockets even when the OS hides ownership.
        if socket.associated_pids.is_empty() {
            endpoints.push((port, protocol, address, None));
        }
        for pid in socket.associated_pids {
            endpoints.push((port, protocol, address, Some(pid)));
        }
    }
    if let Some(pid) = args.pid {
        endpoints.retain(|entry| entry.3 == Some(pid));
    }
    endpoints.sort_unstable();
    endpoints.dedup();
    if endpoints.is_empty() {
        return Ok(vec![]);
    }
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .without_tasks()
            .with_exe(UpdateKind::OnlyIfNotSet),
    );
    let name = |p: &sysinfo::Process| p.name().to_string_lossy().into_owned();
    Ok(endpoints
        .into_iter()
        .map(|(port, protocol, address, pid)| {
            let owner = pid.and_then(|id| system.process(Pid::from_u32(id)));
            let parent = owner.and_then(|p| p.parent());
            Row {
                port,
                protocol,
                address,
                pid,
                process: owner.map(name),
                path: owner
                    .and_then(|p| p.exe())
                    .map(|p| p.to_string_lossy().into_owned()),
                parent_pid: parent.map(|p| p.as_u32()),
                parent: parent.and_then(|id| system.process(id)).map(name),
            }
        })
        .collect())
}
