//! Recorded display facts and their delivery-time audience projection.
use crate::{CardId, ClientEvent, Pid};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::{Deref, Range};

/// Delivery authority chosen by the server, never by a client payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventViewer {
    Seat(Pid),
    Public,
    /// Only the finished replay materializer uses this authority.
    FinishedReplay,
}

/// Only zones an inspection can actually disclose; field movement is a different fact.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum InspectionZone {
    Hand,
    Deck,
    EggDeck,
    Security,
}

/// Private facts have their own type; their public form is derived here, not at emit sites.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PrivateEvent {
    Inspection {
        viewer: Pid,
        player: Pid,
        zone: InspectionZone,
        cards: Vec<CardId>,
    },
}
impl PrivateEvent {
    fn project(&self, audience: EventViewer) -> ClientEvent {
        match self {
            Self::Inspection {
                viewer,
                player,
                zone,
                cards,
            } => {
                let visible = *viewer < 2
                    && (audience == EventViewer::Seat(*viewer)
                        || audience == EventViewer::FinishedReplay);
                ClientEvent::CardsInspected {
                    viewer: *viewer,
                    player: *player,
                    zone: *zone,
                    cards: cards
                        .iter()
                        .map(|card| visible.then(|| card.clone()))
                        .collect(),
                }
            }
        }
    }
}

/// Server-side event storage. The public cache keeps existing public-only engine readers
/// (including warning probes) from acquiring private identities. It is derived on load.
/// There is exactly one slot per fact for every viewer, preserving frame and suffix cursors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventLog {
    public: Vec<ClientEvent>,
    private: BTreeMap<usize, PrivateEvent>,
}
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum RecordedEvent {
    Private { private_event: PrivateEvent },
    Public(Box<ClientEvent>),
}
impl Serialize for EventLog {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for (index, event) in self.public.iter().enumerate() {
            if let Some(event) = self.private.get(&index) {
                seq.serialize_element(&RecordedEvent::Private {
                    private_event: event.clone(),
                })?;
            } else {
                seq.serialize_element(event)?;
            }
        }
        seq.end()
    }
}
impl<'de> Deserialize<'de> for EventLog {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut log = Self::default();
        for event in Vec::<RecordedEvent>::deserialize(deserializer)? {
            match event {
                RecordedEvent::Public(event) => log.push(*event),
                RecordedEvent::Private { private_event } => log.push_private(private_event),
            }
        }
        Ok(log)
    }
}
impl Deref for EventLog {
    type Target = [ClientEvent];
    fn deref(&self) -> &Self::Target {
        &self.public
    }
}
impl EventLog {
    /// Public-only reads are safe by construction; delivery calls `project` for its authority.
    pub fn as_slice(&self) -> &[ClientEvent] {
        &self.public
    }
    /// A declaration alone does not change the board or resolve an effect.
    pub fn has_processing(&self) -> bool {
        self.public
            .iter()
            .any(|event| !matches!(event, ClientEvent::CardDeclared { .. }))
    }
    pub fn project(&self, viewer: EventViewer) -> Vec<ClientEvent> {
        let mut events = self.public.clone();
        for (&index, event) in &self.private {
            events[index] = event.project(viewer);
        }
        events
    }
    pub fn push(&mut self, event: ClientEvent) {
        self.public.push(event);
    }
    pub fn push_private(&mut self, event: PrivateEvent) {
        self.private.insert(self.len(), event.clone());
        self.public.push(event.project(EventViewer::Public));
    }
    pub fn clear(&mut self) {
        self.public.clear();
        self.private.clear();
    }
    pub fn truncate(&mut self, len: usize) {
        self.public.truncate(len);
        self.private.retain(|index, _| *index < len);
    }
    /// Concatenate recorded facts without losing their audience or changing relative order.
    pub fn append(&mut self, other: &Self) {
        let offset = self.len();
        self.public.extend_from_slice(&other.public);
        self.private.extend(
            other
                .private
                .iter()
                .map(|(&i, event)| (offset + i, event.clone())),
        );
    }
    pub fn slice(&self, range: Range<usize>) -> Self {
        let Some(public) = self.public.get(range.clone()) else {
            return Self::default();
        };
        Self {
            public: public.to_vec(),
            private: self
                .private
                .range(range.clone())
                .map(|(&i, event)| (i - range.start, event.clone()))
                .collect(),
        }
    }
    pub fn skip_prefix(&mut self, count: usize) {
        *self = self.slice(count.min(self.len())..self.len());
    }
}
impl From<Vec<ClientEvent>> for EventLog {
    fn from(public: Vec<ClientEvent>) -> Self {
        Self {
            public,
            private: BTreeMap::new(),
        }
    }
}
impl PartialEq<Vec<ClientEvent>> for EventLog {
    fn eq(&self, other: &Vec<ClientEvent>) -> bool {
        self.private.is_empty() && self.public == *other
    }
}
impl PartialEq<EventLog> for Vec<ClientEvent> {
    fn eq(&self, other: &EventLog) -> bool {
        other == self
    }
}

impl IntoIterator for EventLog {
    type Item = ClientEvent;
    type IntoIter = std::vec::IntoIter<ClientEvent>;
    fn into_iter(self) -> Self::IntoIter {
        self.public.into_iter()
    }
}
impl<'a> IntoIterator for &'a EventLog {
    type Item = &'a ClientEvent;
    type IntoIter = std::slice::Iter<'a, ClientEvent>;
    fn into_iter(self) -> Self::IntoIter {
        self.public.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_only_logs_do_not_turn_noops_into_processing() {
        let mut log = EventLog::default();
        assert!(!log.has_processing());
        log.push(ClientEvent::CardDeclared {
            player: 0,
            card: "ST1-03".into(),
            from: crate::CardZone::Hand,
        });
        assert!(!log.has_processing());
        log.push_private(inspection(0));
        assert!(log.has_processing());
        log.clear();
        log.push(ClientEvent::Drew { player: 0, n: 1 });
        assert!(log.has_processing());
    }
    fn inspection(viewer: Pid) -> PrivateEvent {
        PrivateEvent::Inspection {
            viewer,
            player: 1,
            zone: InspectionZone::Security,
            cards: vec!["ST1-03".into(), "ST2-03".into()],
        }
    }
    #[test]
    fn private_identity_requires_matching_authority_and_keeps_one_slot() {
        let mut log = EventLog::default();
        log.push_private(inspection(0));
        for viewer in [
            EventViewer::Seat(1),
            EventViewer::Seat(2),
            EventViewer::Public,
        ] {
            let events = log.project(viewer);
            assert_eq!(events.len(), 1);
            assert!(!serde_json::to_string(&events).unwrap().contains("ST1-03"));
        }
        for viewer in [EventViewer::Seat(0), EventViewer::FinishedReplay] {
            assert!(
                serde_json::to_string(&log.project(viewer))
                    .unwrap()
                    .contains("ST1-03")
            );
        }
        assert!(
            !serde_json::to_string(&log.to_vec())
                .unwrap()
                .contains("ST1-03")
        );
    }
    #[test]
    fn slicing_appending_and_rollback_preserve_authority() {
        let mut log = EventLog::default();
        log.push(ClientEvent::MemoryChanged { to: 1 });
        log.push_private(inspection(0));
        log.push(ClientEvent::MemoryChanged { to: 2 });
        let mut joined = EventLog::default();
        joined.push(ClientEvent::MemoryChanged { to: 3 });
        joined.append(&log.slice(1..3));
        joined.skip_prefix(1);
        assert_eq!(
            joined.project(EventViewer::Seat(0)),
            log.project(EventViewer::Seat(0))[1..]
        );
        assert_eq!(
            joined.project(EventViewer::Seat(1)),
            log.project(EventViewer::Seat(1))[1..]
        );
        joined.truncate(0);
        joined.push(ClientEvent::MemoryChanged { to: 4 });
        assert_eq!(
            joined.project(EventViewer::Seat(0)),
            vec![ClientEvent::MemoryChanged { to: 4 }]
        );
    }
    #[test]
    fn storage_roundtrip_keeps_private_facts_and_reads_legacy_public_arrays() {
        let mut log = EventLog::default();
        log.push_private(inspection(1));
        let stored = serde_json::to_string(&log).unwrap();
        let restored: EventLog = serde_json::from_str(&stored).unwrap();
        assert_eq!(restored, log);
        let old: EventLog = serde_json::from_str(r#"[{"Drew":{"player":0,"n":1}}]"#).unwrap();
        assert_eq!(
            old.project(EventViewer::Public),
            vec![ClientEvent::Drew { player: 0, n: 1 }]
        );
    }
}
