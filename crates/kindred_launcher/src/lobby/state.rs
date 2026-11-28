use kindred_wire::{LOBBY_MODE_CONTINUE, LOBBY_MODE_NEW_GAME};

use crate::lobby::{SaveEntry, Seat};
use crate::two_copies::CopyRole;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LobbyState {
    pub saves: Vec<SaveEntry>,
    pub save: Option<u32>,
    pub own_seat: Option<u8>,
    pub partner_seat: Option<u8>,
    pub own_ready: bool,
    pub partner_ready: bool,
    pub started: bool,
    pub partner_present: bool,
    pub note: Option<String>,
    pub send_seat: bool,
    pub send_ready: bool,
    pub send_save: bool,
}

impl LobbyState {
    pub fn save_entry(&self) -> Option<&SaveEntry> {
        let wanted = self.save?;
        self.saves.iter().find(|save| save.id == wanted)
    }

    pub fn mode(&self) -> u8 {
        if self.save.is_some() {
            LOBBY_MODE_CONTINUE
        } else {
            LOBBY_MODE_NEW_GAME
        }
    }

    pub fn seat_taken_by_partner(&self, seat: u8) -> bool {
        self.partner_present && self.partner_seat == Some(seat)
    }

    pub fn pick_seat(&mut self, role: CopyRole, seat: u8, allowed: impl Fn(u8) -> bool) -> bool {
        let taken = role == CopyRole::Guest && self.seat_taken_by_partner(seat);
        if taken || !allowed(seat) {
            return false;
        }
        if self.own_seat != Some(seat) {
            self.own_seat = Some(seat);
            self.own_changed();
            self.send_seat = true;
        }
        true
    }

    pub fn choose_save(&mut self, id: Option<u32>) {
        if self.save == id {
            return;
        }
        self.save = id;
        self.started = false;
        self.send_save = true;
        self.own_ready = false;
        self.send_ready = true;
    }

    pub fn mirror_host_save(&mut self, id: Option<u32>) {
        self.save = id;
    }

    pub fn set_own_ready(&mut self, ready: bool) {
        if self.own_ready != ready {
            self.own_ready = ready;
            self.send_ready = true;
        }
    }

    pub fn set_partner_ready(&mut self, ready: bool) {
        self.partner_ready = ready;
    }

    pub fn partner_picked(
        &mut self,
        role: CopyRole,
        seat: u8,
        seats: &[Seat],
        allowed: impl Fn(u8) -> bool,
    ) {
        self.partner_seat = Some(seat);
        if role == CopyRole::Guest && self.own_seat == Some(seat) {
            self.own_seat = seats
                .iter()
                .map(|candidate| candidate.id)
                .find(|id| *id != seat && allowed(*id));
            self.own_changed();
            self.send_seat = true;
        }
    }

    pub fn default_own_seat(
        &mut self,
        role: CopyRole,
        seats: &[Seat],
        allowed: impl Fn(u8) -> bool,
    ) {
        let valid = self
            .own_seat
            .is_some_and(|seat| allowed(seat) && !self.guest_conflict(role, seat));
        if valid {
            return;
        }
        let by_save = self
            .save_entry()
            .and_then(|save| save.seat)
            .filter(|seat| role == CopyRole::Host && allowed(*seat));
        let pick = by_save.or_else(|| {
            seats
                .iter()
                .map(|candidate| candidate.id)
                .find(|id| allowed(*id) && !self.guest_conflict(role, *id))
        });
        if pick != self.own_seat {
            self.own_seat = pick;
            self.own_changed();
            self.send_seat = true;
        }
    }

    pub fn ready_allowed(&self, role: CopyRole, can_start: bool) -> bool {
        let save_ok = role == CopyRole::Guest || self.save.is_some() || self.saves.is_empty();
        can_start && self.own_seat.is_some() && save_ok && self.seats_distinct()
    }

    pub fn auto_ready_wanted(&self, role: CopyRole, can_start: bool) -> bool {
        self.partner_present
            && self.partner_seat.is_some()
            && !self.own_ready
            && !self.started
            && self.ready_allowed(role, can_start)
    }

    pub fn start_allowed(&self, role: CopyRole, can_start: bool) -> bool {
        role == CopyRole::Host
            && self.partner_present
            && !self.started
            && self.partner_ready
            && self.ready_allowed(role, can_start)
    }

    pub fn partner_arrived(&mut self) {
        self.partner_present = true;
        self.send_seat = true;
        self.send_ready = true;
        self.send_save = true;
    }

    pub fn partner_gone(&mut self) {
        self.partner_present = false;
        self.partner_seat = None;
        self.partner_ready = false;
        self.own_ready = false;
        self.started = false;
    }

    fn seats_distinct(&self) -> bool {
        match (self.own_seat, self.partner_seat) {
            (Some(own), Some(partner)) if self.partner_present => own != partner,
            _ => true,
        }
    }

    fn guest_conflict(&self, role: CopyRole, seat: u8) -> bool {
        role == CopyRole::Guest && self.seat_taken_by_partner(seat)
    }

    fn own_changed(&mut self) {
        self.started = false;
        if self.own_ready {
            self.own_ready = false;
            self.send_ready = true;
        }
    }
}
