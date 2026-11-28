//! ST17-04 Wendigomon（ウェンディモン） — Green/Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beastkin],
//! Virus.
//! Digivolve: Green Lv.3: Cost 3 / Purple Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Terriermon]/[Lopmon] in name: Cost 2
//!         [On Play][When Digivolving] Delete 1 level 3 or lower Digimon. If this effect deleted one
//!           of your Digimon, you may play 1 level 3 Digimon card with [Terriermon] or [Lopmon] in
//!           its name from your trash without paying the cost.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::st17_04 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_04::DELETE_PROMPT;

use crate::decision::prompt::catalog::st17_04::REVIVE_PICK;

fn lv3_terriermon_or_lopmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && (query::NAME_CONTAINS_TERRIERMON.matches(&d) || query::NAME_CONTAINS_LOPMON.matches(&d))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::any_digimon().max_level(3), false, &DELETE_PROMPT)?
    else {
        return Ok(Outcome::Nothing); // "Delete 1 …" — no legal target
    };
    // "If this effect deleted one of YOUR Digimon" — the target must be yours AND really leave.
    let own = ctx.game.battle(p).any(|i| i.iid() == target);
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: target.clone(),
        }],
        move |ctx, applied| {
            // A target saved by ＜Evade＞ / ＜Armor Purge＞ / immunity was NOT deleted, so the
            // revive is not offered at all.
            if !own || !applied.deleted(target) {
                return Ok(Outcome::Nothing);
            }
            revive_from_trash(ctx)
        },
    ))
}

/// Step 2: "you may play 1 level 3 Digimon card with [Terriermon] or [Lopmon] in its name from
/// your trash without paying the cost" — over the trash as it stands after the delete (the
/// just-deleted stack's cards are in it). Labeled gate, then a mandatory pick.
fn revive_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv3_terriermon_or_lopmon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let pick = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_from_cards_prompt(opts, 0, 1, &REVIVE_PICK),
    )?; // mandatory after gate
    let Some((index, _)) = pick.first().and_then(|&j| cands.get(j).cloned()) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-04",
    name: "ウェンディモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("テリアモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("ロップモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Delete 1 level 3 or lower Digimon. If this effect deleted one of your Digimon, you may play 1 level 3 Digimon card with [Terriermon] or [Lopmon] in its name from your trash without paying the cost.",
            "【登場時】【進化時】Lv.3以下のデジモン1体を消滅させる。この効果で自分のデジモンを消滅させたなら、自分のトラッシュから、名称に「テリアモン」/「ロップモン」を含むLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】消滅1隻Lv.3以下的數碼寶貝。若我方數碼寶貝因此效果消滅，從我方廢卡區中，1張名稱包含「大耳獸」/「黑大耳獸」Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】消灭1只等级不高于Lv.3的数码宝贝。若通过此效果消灭了我方的数码宝贝，则可以从我方的废弃区中，不支付费用登场1张名称中包含“梗犬兽”/“垂耳兔兽”的Lv.3数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TERRIERMON: CardDef = CardDef {
        number: "ST17-02",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_delete_own_revives_terriermon() {
        // Play Wendigomon from hand (cost 5) → its [On Play] deletes own Smallmon, then plays the
        // trashed Terriermon for free.
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100; // played instances (Wendigomon, the revived Terriermon) get fresh iids
        g.players[0].hand = vec!["ST17-04".into()];
        g.players[0].battle.push(stack_of(2, &["T-SMALL"])); // own Lv.3 to delete
        g.players[0].trash = vec!["ST17-02".into()]; // Terriermon in trash
        let mut e = Engine::new(g, &reg);
        // PlayFromHand → On Play fires: pick delete target (iid 2), then gate (yes), then pick trash play (index 0).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision present")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // revive gate: yes
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Smallmon deleted; Terriermon played from trash; trash no longer holds it.
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "own Smallmon was deleted"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-02")),
            "Terriermon was played from the trash"
        );
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-02".to_string()),
            "the played Terriermon left the trash"
        );
    }

    // §B-3a: the deleted own Lv.3 IS a [Terriermon] — the continuation reads the
    // post-delete trash, so the just-deleted card itself is offered and revived (no other copy
    // was in the trash).
    #[test]
    fn the_just_deleted_terriermon_is_revived_from_the_trash() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST17-04".into()];
        g.players[0].battle.push(stack_of(2, &["ST17-02"])); // your Terriermon, the delete target
        g.players[0].trash = vec!["T-SMALL".into()]; // no Terriermon in the trash yet
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut revive_options = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision present")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    revive_options = Some(options.clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            revive_options,
            Some(vec!["ST17-02".to_string()]),
            "the just-deleted Terriermon is the (only) revive candidate"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original instance was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-02")),
            "…and the Terriermon came back from the trash for free"
        );
        assert_eq!(c.players[0].trash, vec!["T-SMALL".to_string()]);
    }

    // §B-1e: you choose your own Lv.3 but it has ＜Evade＞ and you evade — nothing was
    // deleted, so "if this effect deleted one of your Digimon" is NOT met: no revive gate is
    // asked even though a Terriermon sits in the trash.
    #[test]
    fn evaded_own_target_means_no_revive() {
        static EVADER: CardDef = CardDef {
            number: "T-EVA3",
            name: "Evademon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST17-04".into()];
        g.players[0].battle.push(stack_of(2, &["T-EVA3"])); // your evader, the delete target
        g.players[0].trash = vec!["ST17-02".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut asked_revive = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision present").clone();
            if d.prompt.label.as_ref() == Some(&GATED_PLAY_PICK_PROMPT) {
                asked_revive = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                // The ＜Evade＞ yes/no: evade.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let evader = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the evader survived");
        assert!(evader.suspended, "…by suspending (＜Evade＞)");
        assert!(!asked_revive, "not deleted ⇒ no revive gate");
        assert_eq!(
            c.players[0].trash,
            vec!["ST17-02".to_string()],
            "the Terriermon stayed in the trash"
        );
    }

    // box #1 [When Digivolving] (real drive): the same body off the printed Green Lv.3 cost-3 line.
    // The source is named "Smallmon", so the cheaper [Terriermon]/[Lopmon] name-lines don't match
    // and only ONE digivolve line is available (no mode choice).
    #[test]
    fn when_digivolving_delete_own_revives_terriermon() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-SMALL"])); // the Green Lv.3 digivolve source
        g.players[0].battle.push(stack_of(2, &["T-SMALL"])); // own Lv.3 to delete
        g.players[0].hand = vec!["ST17-04".into()];
        g.players[0].deck = vec!["T-SMALL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["ST17-02".into()]; // Terriermon in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision present")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST17-04"),
            "the digivolve landed"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "[When Digivolving] deleted your own Lv.3"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-02")),
            "and revived the trashed [Terriermon] for free"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-02".to_string())
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = true;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
