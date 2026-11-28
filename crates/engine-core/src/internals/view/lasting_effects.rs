use super::*;
use crate::state::{BuffKind, FutureLeave, FutureLeaveAt, PendingProcessing};
use crate::{Duration, EffectOrigin};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum InstanceEffectKind {
    Modifier,
    GrantedEffect,
    SkipUnsuspend { dp_at_most: Option<i32> },
    Processing(PromptText),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum InstanceEffectState {
    Active,
    Inactive,
    Scheduled,
}

/// An authoritative contribution or reservation; it is never reconstructed from events.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstanceEffectView {
    pub kind: InstanceEffectKind,
    pub state: InstanceEffectState,
    pub origin: Option<FieldEffectOrigin>,
    pub expiry: Option<FieldEffectExpiry>,
    pub repeated: bool,
    pub modifiers: Vec<ModifierView>,
    pub granted_effect: Option<crate::EffectRef>,
}

fn expiry(game: &Game, until: Duration) -> Option<FieldEffectExpiry> {
    match until {
        Duration::UntilEndOfYourNextTurn | Duration::UntilEndOfOpponentsNextTurn => None,
        _ => Some(super::field_effects::expiry(game, until)),
    }
}

fn row(
    kind: InstanceEffectKind,
    state: InstanceEffectState,
    origin: Option<FieldEffectOrigin>,
    expiry: Option<FieldEffectExpiry>,
) -> InstanceEffectView {
    InstanceEffectView {
        kind,
        state,
        origin,
        expiry,
        repeated: false,
        modifiers: vec![],
        granted_effect: None,
    }
}

fn event_origin(by: &crate::EventEffect, registry: &Registry) -> FieldEffectOrigin {
    if let Some(origin) = &by.display_origin {
        return origin.clone();
    }
    let section = by.effect_ref.as_ref().and_then(|reference| {
        registry
            .get(&reference.card)?
            .effect_texts
            .iter()
            .find(|text| text.id == reference.id)
            .map(|text| text.section)
    });
    let granted = by.granter.is_some() || section == Some(crate::EffectSection::Granted);
    FieldEffectOrigin {
        card: by.source.clone(),
        controller: Some(by.controller),
        effect_ref: by.effect_ref.clone(),
        actor: by.actor,
        source_instance: if granted { None } else { by.source_iid },
        granter: by.granter,
        inherited: section == Some(crate::EffectSection::Inherited),
        link: section == Some(crate::EffectSection::Link),
        granted,
        acquired: false,
        granted_by: vec![],
        invoked_from: by
            .effect_ref
            .as_ref()
            .filter(|reference| !granted && reference.card != by.source)
            .map(|reference| reference.card.clone()),
    }
}

fn leave_expiry(game: &Game, leave: &FutureLeave) -> FieldEffectExpiry {
    let target = match leave.at {
        FutureLeaveAt::OwnTurnEnd => leave.controller,
        FutureLeaveAt::OpponentTurnEnd => 1usize.saturating_sub(leave.controller),
    };
    let earliest = game.turn_count.max(leave.when_turn_count);
    let first_player = if earliest.saturating_sub(game.turn_count).is_multiple_of(2) {
        game.turn
    } else {
        1usize.saturating_sub(game.turn)
    };
    FieldEffectExpiry::TurnEnd {
        turn_count: earliest.saturating_add(u32::from(first_player != target)),
        player: target,
    }
}

fn processing_view(
    game: &Game,
    registry: &Registry,
    iid: Iid,
    processing: &PendingProcessing,
) -> Option<InstanceEffectView> {
    let (kind, by, until, repeated) = match processing {
        PendingProcessing::Delete(delete)
            if delete.iid == iid
                && delete
                    .expires_turn
                    .is_none_or(|last| game.turn_count <= last) =>
        {
            (
                InstanceEffectKind::Processing(processing.label()),
                delete.by.as_ref(),
                if delete.expires_turn.is_none() {
                    FieldEffectExpiry::EveryTurnEnd
                } else {
                    super::field_effects::expiry(game, Duration::ThisTurn)
                },
                true,
            )
        }
        PendingProcessing::Return(returning) if returning.iid == iid => (
            InstanceEffectKind::Processing(processing.label()),
            returning.by.as_ref(),
            super::field_effects::expiry(game, Duration::ThisTurn),
            true,
        ),
        PendingProcessing::Leave(leave) if leave.iid == iid => (
            InstanceEffectKind::Processing(processing.label()),
            leave.by.as_ref(),
            leave_expiry(game, leave),
            leave.repeat,
        ),
        PendingProcessing::Burst { iid: target, .. } if *target == iid => (
            InstanceEffectKind::Processing(processing.label()),
            None,
            super::field_effects::expiry(game, Duration::ThisTurn),
            false,
        ),
        _ => return None,
    };
    let mut view = row(
        kind,
        InstanceEffectState::Scheduled,
        by.map(|by| event_origin(by, registry)),
        Some(until),
    );
    if let PendingProcessing::Burst { origin, .. } = processing {
        view.origin = origin.clone();
    }
    view.repeated = repeated;
    Some(view)
}

pub(super) fn instance_effects(
    inst: &Instance,
    board: Board<'_>,
    registry: &Registry,
    in_battle: bool,
    mods: &[Modifier],
    buff_positions: &[(usize, usize)],
    printed_dp: Option<i32>,
) -> Vec<InstanceEffectView> {
    let game = board.raw();
    let mut out = Vec::new();
    if in_battle {
        let lost = crate::not_in_force(printed_dp, mods);
        for (slot, buff) in inst.buffs.iter().enumerate() {
            let skipped = match buff.kind {
                BuffKind::SkipUnsuspend => Some(None),
                BuffKind::SkipUnsuspendIfDpAtMost(cap) => Some(Some(cap)),
                _ => None,
            };
            if let Some(dp_at_most) = skipped {
                let owner = crate::state::find_instance(game, inst.iid).map(|(owner, _)| owner);
                out.push(row(
                    InstanceEffectKind::SkipUnsuspend { dp_at_most },
                    InstanceEffectState::Scheduled,
                    buff.origin.clone(),
                    owner.map(|player| FieldEffectExpiry::NextUnsuspend { player }),
                ));
                continue;
            }
            let mut raw = Vec::new();
            crate::state::push_buff_modifiers(&buff.kind, slot, &mut raw);
            let mut positions: Vec<_> = buff_positions
                .iter()
                .filter(|(_, origin)| *origin == slot)
                .map(|(index, _)| *index)
                .collect();
            let mut view = row(
                InstanceEffectKind::Modifier,
                InstanceEffectState::Inactive,
                buff.origin.clone(),
                expiry(game, buff.duration),
            );
            for modifier in raw {
                let Some(visible) = super::modifier_view(&modifier, inst) else {
                    continue;
                };
                let matching = positions
                    .iter()
                    .position(|index| mods.get(*index) == Some(&modifier));
                let active = matching.is_some_and(|position| {
                    let index = positions.remove(position);
                    !lost.get(index).copied().unwrap_or(true)
                });
                if active {
                    view.state = InstanceEffectState::Active;
                    view.modifiers.push(visible);
                } else {
                    view.modifiers
                        .push(ModifierView::Superseded(Box::new(visible)));
                }
            }
            if !view.modifiers.is_empty() {
                out.push(view);
            }
        }
        let reader = crate::sim::Reader::at_budget(board, registry);
        for installed in &inst.installed {
            let Some(def) = registry.get(&installed.source) else {
                continue;
            };
            let dormant = reader.granted_box_is_dormant(
                inst.iid,
                &installed.source,
                installed.effect_idx,
                installed.granter,
                Some(&EffectOrigin::Granted {
                    host: inst.iid,
                    id: installed.id,
                }),
                installed.granted_source,
            );
            let on_turn = def
                .effects
                .get(installed.effect_idx)
                .zip(crate::state::find_instance(game, inst.iid))
                .is_some_and(|(effect, (owner, _))| {
                    crate::state::turn_scope_active(game.turn, owner, effect.turn)
                });
            let mut view = row(
                InstanceEffectKind::GrantedEffect,
                if dormant || !on_turn {
                    InstanceEffectState::Inactive
                } else {
                    InstanceEffectState::Active
                },
                installed.display_origin.clone(),
                expiry(game, installed.expires),
            );
            view.granted_effect = def.effect_ref(installed.effect_idx);
            out.push(view);
        }
        for lock in crate::state::active_timed_field_restrictions_on(board, registry, inst.iid) {
            let mut view = row(
                InstanceEffectKind::Modifier,
                InstanceEffectState::Active,
                lock.origin.clone(),
                expiry(game, lock.until),
            );
            view.modifiers
                .push(super::restriction_view(&lock.restriction));
            out.push(view);
        }
    }
    let mut processing: Vec<PendingProcessing> = game
        .pending_eot_deletes
        .iter()
        .cloned()
        .map(PendingProcessing::Delete)
        .chain(
            game.pending_eot_returns
                .iter()
                .cloned()
                .map(PendingProcessing::Return),
        )
        .chain(
            game.pending_future_leaves
                .iter()
                .cloned()
                .map(PendingProcessing::Leave),
        )
        .chain(
            game.burst_pending
                .iter()
                .map(|burst| PendingProcessing::Burst {
                    iid: burst.iid,
                    controller: game.turn,
                    origin: burst.origin.clone(),
                }),
        )
        .collect();
    let mut matched = vec![false; processing.len()];
    for pending in &game.pending {
        if let Some(item) = &pending.processing {
            if let Some(index) = processing.iter().enumerate().position(|(index, old)| {
                !matched.get(index).copied().unwrap_or(true) && old == item
            }) {
                if let Some(used) = matched.get_mut(index) {
                    *used = true;
                }
            } else {
                processing.push(item.clone());
            }
        }
    }
    out.extend(
        processing
            .iter()
            .filter_map(|item| processing_view(game, registry, inst.iid, item)),
    );
    out
}
