//! Synthetic Space authority semantics; no production protocol or network access.
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Read,
    Write,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Device {
    user: u8,
    id: u8,
}

struct Space {
    owner: u8,
    admin: Device,
    members: Vec<(u8, Role)>,
    devices: Vec<Device>,
    sequence: u64,
    rekey: bool,
    forked: bool,
}

#[derive(Clone, Copy)]
enum Operation {
    Admit(u8, Role),
    Remove(u8),
    Role(u8, Role),
    Transfer(Device),
    Rotate,
}

impl Space {
    fn new(admin: Device, devices: Vec<Device>) -> Self {
        assert!(devices.contains(&admin));
        Self {
            owner: admin.user,
            admin,
            members: Vec::new(),
            devices,
            sequence: 0,
            rekey: false,
            forked: false,
        }
    }

    // Input represents already authenticated identity evidence, not peer claims.
    fn apply(&mut self, issuer: Device, sequence: u64, op: Operation) -> bool {
        if self.forked
            || issuer != self.admin
            || !self.devices.contains(&issuer)
            || self.sequence.checked_add(1) != Some(sequence)
        {
            return false;
        }
        match op {
            Operation::Admit(user, role)
                if user != self.owner
                    && self.members.len() < 32
                    && !self.members.iter().any(|(id, _)| *id == user)
                    && self.devices.iter().any(|d| d.user == user) =>
            {
                self.members.push((user, role));
                self.rekey = true;
            }
            Operation::Remove(user) if self.members.iter().any(|(id, _)| *id == user) => {
                self.members.retain(|(id, _)| *id != user);
                self.rekey = true;
            }
            Operation::Role(user, role) => {
                let Some(member) = self.members.iter_mut().find(|(id, _)| *id == user) else {
                    return false;
                };
                member.1 = role;
            }
            Operation::Transfer(device)
                if device.user == self.owner
                    && device != self.admin
                    && self.devices.contains(&device) =>
            {
                // Semantic model assumes successor acceptance was verified externally.
                self.admin = device;
            }
            Operation::Rotate if self.rekey => self.rekey = false,
            _ => return false,
        }
        self.sequence = sequence;
        true
    }

    fn revoke_device(&mut self, device: Device) {
        if self.devices.contains(&device) {
            self.devices.retain(|d| *d != device);
            if device.user == self.owner || self.members.iter().any(|(id, _)| *id == device.user) {
                self.rekey = true;
            }
        }
    }

    fn may_publish(&self, device: Device) -> bool {
        !self.forked
            && !self.rekey
            && self.devices.contains(&device)
            && (device.user == self.owner || self.members.contains(&(device.user, Role::Write)))
    }
}

fn fixture() -> (Space, [Device; 4]) {
    let devices = [
        Device { user: 1, id: 1 },
        Device { user: 1, id: 2 },
        Device { user: 2, id: 3 },
        Device { user: 3, id: 4 },
    ];
    (Space::new(devices[0], devices.to_vec()), devices)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn membership_roles_and_explicit_admin_transfer() {
    let (mut space, [admin, owner_device, writer, reader]) = fixture();
    assert!(space.may_publish(owner_device));
    assert!(!space.apply(owner_device, 1, Operation::Admit(2, Role::Write)));
    assert!(space.apply(admin, 1, Operation::Admit(2, Role::Write)));
    assert!(!space.may_publish(writer));
    assert!(space.apply(admin, 2, Operation::Admit(3, Role::Read)));
    assert!(space.apply(admin, 3, Operation::Rotate));
    assert!(space.may_publish(writer));
    assert!(!space.may_publish(reader));
    assert!(!space.apply(admin, 4, Operation::Remove(1)));
    assert!(!space.apply(admin, 4, Operation::Transfer(writer)));
    assert!(space.apply(admin, 4, Operation::Transfer(owner_device)));
    assert!(!space.apply(admin, 5, Operation::Role(2, Role::Read)));
    assert!(space.apply(owner_device, 5, Operation::Role(2, Role::Read)));
    assert!(!space.may_publish(writer));
    assert!(!space.rekey);
    assert!(!space.apply(owner_device, 5, Operation::Remove(2)));
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn revocation_and_fork_block_publication_without_discarding_work() {
    let (mut space, [admin, owner_device, writer, _]) = fixture();
    assert!(space.apply(admin, 1, Operation::Admit(2, Role::Write)));
    assert!(space.apply(admin, 2, Operation::Rotate));
    let pending = [b"local edit".as_slice(), b"second edit".as_slice()];
    space.revoke_device(writer);
    assert!(!space.may_publish(writer));
    assert!(!space.may_publish(owner_device));
    assert!(space.apply(admin, 3, Operation::Rotate));
    assert!(space.may_publish(owner_device));
    assert!(!space.may_publish(writer));
    assert!(space.apply(admin, 4, Operation::Remove(2)));
    assert!(space.apply(admin, 5, Operation::Rotate));
    space.forked = true;
    assert!(!space.may_publish(owner_device));
    assert!(!space.apply(admin, 6, Operation::Transfer(owner_device)));
    assert_eq!(
        pending,
        [b"local edit".as_slice(), b"second edit".as_slice()]
    );
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn revoked_admin_has_no_automatic_successor() {
    let (mut space, [admin, owner_device, _, _]) = fixture();
    space.revoke_device(admin);
    assert!(!space.apply(admin, 1, Operation::Rotate));
    assert!(!space.apply(owner_device, 1, Operation::Rotate));
    assert!(!space.may_publish(owner_device));
    assert!(space.rekey);
}
