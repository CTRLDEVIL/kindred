use kindred_wire::{LOBBY_MODE_CONTINUE, LOBBY_MODE_NEW_GAME};

use crate::lobby::{LaunchRequest, SaveEntry, Seat};
use crate::two_copies::CopyRole;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LobbyState {
    pub saves: Vec<SaveEntry>,
    pub save: Option<u32>,
    pub own_seat: Option<u8>,
    pub partner_seat: Option<u8>,
    pub started: bool,
    pub start_waits_for_own_game: Option<u8>,
    pub own_game_was_up: bool,
    pub partner_present: bool,
    pub member_count: usize,
    pub note: Option<String>,
    pub send_seat: bool,
    pub send_save: bool,
    pub start_latched: bool,
    pub pending_start: Option<LaunchRequest>,
    pub seatless: bool,
    pub drop_in_out: bool,
    pub last_role: Option<CopyRole>,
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
    }

    pub fn mirror_host_save(&mut self, id: Option<u32>) {
        self.save = id;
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

    pub fn seat_and_save_valid(&self, role: CopyRole, can_start: bool) -> bool {
        let save_ok = role == CopyRole::Guest || self.save.is_some() || self.saves.is_empty();
        can_start && (self.seatless || self.own_seat.is_some()) && save_ok && self.seats_distinct()
    }

    pub fn start_allowed(&self, role: CopyRole, can_start: bool) -> bool {
        if self.drop_in_out {
            return role == CopyRole::Host
                && !self.started
                && self.seat_and_save_valid(role, can_start);
        }
        role == CopyRole::Host
            && self.partner_present
            && (self.seatless || self.partner_seat.is_some())
            && !self.started
            && self.seat_and_save_valid(role, can_start)
    }

    pub fn join_game_allowed(&self, role: CopyRole, host_in_game: bool, can_start: bool) -> bool {
        self.drop_in_out
            && role == CopyRole::Guest
            && host_in_game
            && !self.started
            && self.seat_and_save_valid(role, can_start)
    }

    pub fn partner_arrived(&mut self) {
        self.partner_present = true;
        self.send_seat = true;
        self.send_save = true;
    }

    pub fn partner_gone(&mut self) {
        self.partner_present = false;
        self.member_count = 0;
        self.partner_seat = None;
        if !self.drop_in_out {
            self.started = false;
            self.start_waits_for_own_game = None;
        }
    }

    pub fn session_closed(&mut self) {
        self.partner_present = false;
        self.member_count = 0;
        self.partner_seat = None;
        self.started = false;
        self.own_game_was_up = false;
        self.start_waits_for_own_game = None;
        self.last_role = None;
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
    }
}
