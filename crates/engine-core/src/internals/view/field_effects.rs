use super::*;
use crate::{AuraRecipient, AuraSide, Duration};

/// Public activation identity; no live instance or hidden zone is needed to display it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FieldEffectOrigin {
    pub card: CardId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<Pid>,
    pub effect_ref: Option<crate::EffectRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Iid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_instance: Option<Iid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granter: Option<Pid>,
    #[serde(default)]
    pub inherited: bool,
    #[serde(default)]
    pub link: bool,
    #[serde(default)]
    pub granted: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub acquired: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoked_from: Option<CardId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted_by: Vec<FieldEffectOrigin>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum FieldEffectExpiry {
    TurnEnd { turn_count: u32, player: Pid },
    AttackEnd,
    NextUnsuspend { player: Pid },
    Permanent,
    EveryTurnEnd,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum FieldEffectCondition {
    Any(Vec<FieldEffectCondition>),
    Color(Color),
    DigiBurst,
    LevelAtMost(u8),
    LevelAtLeast(u8),
    DigivolutionCardsAtMost(usize),
    PlayCostAtMost(i32),
    DpAtMost(i32),
    Suspended(bool),
    Trait(PromptText),
    Keyword { name: String, value: Option<i32> },
}

/// One active, whole-side period effect, independent of its current recipient count.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldEffectView {
    pub kind: String,
    pub affected: Vec<Pid>,
    pub subject: String,
    pub expiry: FieldEffectExpiry,
    pub origin: Option<FieldEffectOrigin>,
    pub modifiers: Vec<ModifierView>,
    pub conditions: Vec<FieldEffectCondition>,
    pub value: Option<i32>,
    pub granted_effect: Option<crate::EffectRef>,
}

pub(super) fn expiry(game: &Game, duration: Duration) -> FieldEffectExpiry {
    let count = match duration {
        Duration::ThisTurn => game.turn_count,
        Duration::UntilNextTurn => game.turn_count.saturating_add(1),
        Duration::UntilEndOfTurnCount(count) => count,
        Duration::UntilEndOfAttack(_) => return FieldEffectExpiry::AttackEnd,
        _ => return FieldEffectExpiry::Permanent,
    };
    FieldEffectExpiry::TurnEnd {
        turn_count: count,
        player: if count.saturating_sub(game.turn_count) % 2 == 0 {
            game.turn
        } else {
            1 - game.turn
        },
    }
}

fn effect(
    game: &Game,
    kind: &str,
    affected: Vec<Pid>,
    subject: &str,
    duration: Duration,
    origin: Option<FieldEffectOrigin>,
) -> FieldEffectView {
    FieldEffectView {
        kind: kind.into(),
        affected,
        subject: subject.into(),
        expiry: expiry(game, duration),
        origin,
        modifiers: vec![],
        conditions: vec![],
        value: None,
        granted_effect: None,
    }
}

fn affected(controller: Pid, side: AuraSide) -> Vec<Pid> {
    vec![match side {
        AuraSide::Own => controller,
        AuraSide::Opponent => 1 - controller,
    }]
}

fn trait_condition(t: &str) -> FieldEffectCondition {
    FieldEffectCondition::Trait(PromptText::owned(
        crate::display_name::display_name(t, 0).to_owned(),
        crate::display_name::display_name(t, 1).to_owned(),
        crate::display_name::display_name(t, 2).to_owned(),
        crate::display_name::display_name(t, 3).to_owned(),
    ))
}

pub(in crate::internals) fn timed_aura_origin(
    aura: &crate::TimedAura,
) -> Option<FieldEffectOrigin> {
    aura.display_origin.clone().or_else(|| {
        aura.dp_source.as_ref().map(|src| FieldEffectOrigin {
            card: src.source.clone(),
            controller: aura
                .provenance
                .map(|source| source.granter)
                .or_else(|| (!src.granted).then_some(src.source_owner)),
            granter: src.granted.then_some(src.source_owner),
            effect_ref: src.effect_ref.clone(),
            inherited: src.inherited,
            link: src.link,
            granted: src.granted,
            invoked_from: src.invoked_from.clone(),
            ..FieldEffectOrigin::default()
        })
    })
}

pub(super) fn field_effects(game: &Game, registry: &Registry) -> Vec<FieldEffectView> {
    let mut out = Vec::new();
    for aura in &game.timed_auras {
        if aura.controller >= game.players.len() {
            continue;
        }
        let origin = timed_aura_origin(aura);
        let mut row = effect(
            game,
            "aura",
            affected(aura.controller, aura.side),
            "digimon",
            aura.until,
            origin,
        );
        if aura.dp != 0 {
            row.modifiers.push(ModifierView::Dp(aura.dp));
        }
        if aura.play_cost != 0 {
            row.modifiers.push(ModifierView::PlayCost(aura.play_cost));
        }
        if let Some(kw) = aura.keyword.and_then(|kw| kw.to_property()) {
            let (name, value) = property_tag(&kw);
            row.modifiers.push(ModifierView::Keyword { name, value });
        }
        if let Some(r) = aura.restriction {
            row.modifiers
                .push(ModifierView::Restrict(restriction_tag(&r).into()));
        }
        if let Some(i) = aura.immunity {
            row.modifiers
                .push(ModifierView::Immune(immunity_tag(&i).into()));
        }
        if let Some(scope) = aura.attack_unsuspended_scope {
            row.modifiers.push(attack_unsuspended_view(scope));
        }
        if let Some((card, index)) = &aura.effect {
            row.granted_effect = registry.get(card).and_then(|d| d.effect_ref(*index));
        }
        if let Some(recipient) = &aura.recipient {
            row.conditions.push(match recipient {
                AuraRecipient::AnyKeyword(keywords) => FieldEffectCondition::Any(
                    keywords
                        .iter()
                        .filter_map(|kw| {
                            let (name, value) = property_tag(&kw.to_property()?);
                            Some(FieldEffectCondition::Keyword { name, value })
                        })
                        .collect(),
                ),
                AuraRecipient::ColorOrTrait { color, trait_name } => {
                    FieldEffectCondition::Any(vec![
                        FieldEffectCondition::Color(*color),
                        trait_condition(trait_name),
                    ])
                }
                AuraRecipient::AnyTrait(traits) => {
                    FieldEffectCondition::Any(traits.iter().map(|t| trait_condition(t)).collect())
                }
                AuraRecipient::DigiBurst => FieldEffectCondition::DigiBurst,
            });
        }
        if let Some(n) = aura.max_level {
            row.conditions.push(FieldEffectCondition::LevelAtMost(n));
        }
        if let Some(n) = aura.min_level {
            row.conditions.push(FieldEffectCondition::LevelAtLeast(n));
        }
        if let Some(n) = aura.max_digivolution_cards {
            row.conditions
                .push(FieldEffectCondition::DigivolutionCardsAtMost(n));
        }
        if let Some(n) = aura.max_play_cost {
            row.conditions.push(FieldEffectCondition::PlayCostAtMost(n));
            row.subject = "field".into();
        }
        if let Some(v) = aura.suspended {
            row.conditions.push(FieldEffectCondition::Suspended(v));
        }
        if let Some(t) = &aura.required_trait {
            row.conditions.push(trait_condition(t));
        }
        if let Some(kw) = aura.requires_keyword.and_then(|kw| kw.to_property()) {
            let (name, value) = property_tag(&kw);
            row.conditions
                .push(FieldEffectCondition::Keyword { name, value });
        }
        out.push(row);
    }
    for lock in &game.timed_field_restrictions {
        if lock.controller >= game.players.len() {
            continue;
        }
        let mut row = effect(
            game,
            "aura",
            affected(lock.controller, lock.side),
            match lock.recipient {
                crate::FieldRecipient::All | crate::FieldRecipient::Suspended => "field",
                crate::FieldRecipient::Tamer => "tamer",
            },
            lock.until,
            lock.origin.clone(),
        );
        if lock.recipient == crate::FieldRecipient::Suspended {
            row.conditions.push(FieldEffectCondition::Suspended(true));
        }
        row.modifiers.push(ModifierView::Restrict(
            restriction_tag(&lock.restriction).into(),
        ));
        out.push(row);
    }
    for lock in &game.next_unsuspend_phase_locks {
        if lock.player >= game.players.len() {
            continue;
        }
        let mut row = effect(
            game,
            "nextUnsuspend",
            vec![lock.player],
            if lock.digimon_only {
                "digimon"
            } else {
                "field"
            },
            Duration::Permanent,
            lock.origin.clone(),
        );
        row.expiry = FieldEffectExpiry::NextUnsuspend {
            player: lock.player,
        };
        if let Some(cap) = lock.max_dp {
            row.conditions.push(FieldEffectCondition::DpAtMost(cap));
        }
        out.push(row);
    }
    for lock in &game.timed_option_locks {
        if lock.0 >= game.players.len() {
            continue;
        }
        out.push(effect(
            game,
            "optionLock",
            vec![lock.0],
            "player",
            lock.1,
            lock.2.clone(),
        ));
    }
    for (pid, player) in game.players.iter().enumerate() {
        for buff in &player.security_buffs {
            let mut row = effect(
                game,
                "aura",
                vec![pid],
                "security",
                buff.duration,
                buff.origin.clone(),
            );
            row.modifiers.push(ModifierView::Dp(buff.delta));
            out.push(row);
        }
    }
    // These existing markers own their lifetimes; attribution cannot keep an expired one alive.
    let mut marker = |key: &str, player: Pid, duration: Duration, value: Option<i32>| {
        if player >= game.players.len() {
            return;
        }
        let mut row = effect(
            game,
            key,
            vec![player],
            "player",
            duration,
            game.field_effect_origins.get(key).cloned(),
        );
        row.value = value;
        out.push(row);
    };
    for (key, player) in [
        (
            "cant_play_digimon_by_effect",
            game.cant_play_digimon_by_effect,
        ),
        ("cant_play_tamer_by_effect", game.cant_play_tamer_by_effect),
        (
            "cant_play_from_trash_by_effect",
            game.cant_play_from_trash_by_effect,
        ),
        ("cant_on_play_effects_by", game.cant_on_play_effects_by),
        (
            "no_effect_security_adds_for",
            game.no_effect_security_adds_for,
        ),
    ] {
        if let Some(p) = player {
            marker(
                key,
                p,
                if game.turn == p {
                    Duration::ThisTurn
                } else {
                    Duration::UntilNextTurn
                },
                None,
            );
        }
    }
    for (key, entry) in [
        (
            "cant_play_digimon_under_dp_by_effect",
            game.cant_play_digimon_under_dp_by_effect,
        ),
        (
            "cant_move_digimon_under_dp_by_effect",
            game.cant_move_digimon_under_dp_by_effect,
        ),
    ] {
        if let Some((p, n)) = entry {
            marker(
                key,
                p,
                if game.turn == p {
                    Duration::ThisTurn
                } else {
                    Duration::UntilNextTurn
                },
                Some(n),
            );
        }
    }
    for (key, entry) in [
        (
            "opp_cost10plus_cant_attack_players",
            game.opp_cost10plus_cant_attack_players,
        ),
        (
            "opp_cant_suspend_except_highest",
            game.opp_cant_suspend_except_highest,
        ),
    ] {
        if let Some((p, count)) = entry
            && count >= game.turn_count
        {
            marker(key, p, Duration::UntilEndOfTurnCount(count), None);
        }
    }
    if let Some(p) = game
        .security_effects_suppressed_by
        .filter(|&p| p < game.players.len())
    {
        marker(
            "security_effects_suppressed_by",
            1 - p,
            Duration::ThisTurn,
            None,
        );
    }
    if game.no_battle_deletion_this_turn {
        out.push(effect(
            game,
            "no_battle_deletion_this_turn",
            vec![0, 1],
            "digimon",
            Duration::ThisTurn,
            game.field_effect_origins
                .get("no_battle_deletion_this_turn")
                .cloned(),
        ));
    }
    out
}

impl crate::internals::loop_references::LoopReferences for FieldEffectOrigin {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        _mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        // Display links cannot keep a retired gameplay identity reachable.
        let Self {
            card: _,
            controller: _,
            effect_ref: _,
            actor,
            source_instance,
            granter: _,
            inherited: _,
            link: _,
            granted: _,
            acquired: _,
            invoked_from: _,
            granted_by,
        } = self;
        granted_by.clear();
        *actor = None;
        *source_instance = None;
        Ok(())
    }
}
