//! BT24-086 The Crossroad Witch（三叉路の魔女） — Tamer / Black / play 3 / [SEEKERS].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When any of your Digimon are played or digivolve, you may ＜Mind Link＞ with 1 of
//!     your Digimon with the [X Antibody], [DigiPolice] or [SEEKERS] trait.
//!   (Rule) Also treated as Name: [Shuu Yulin] and has Trait: [DigiPolice].
//! [Inherited]
//!   [All Turns] This [X Antibody], [DigiPolice] or [SEEKERS] trait Digimon gains ＜Alliance＞ and
//!     ＜Reboot＞.
//!   [End of All Turns] You may play 1 [Shuu Yulin] from this Digimon's digivolution cards
//!     without paying the cost.
//! Q&A: Q5674 — the inherited [End of All Turns] may play THIS card itself (its (Rule) name IS
//!   [Shuu Yulin]).

use crate::card_query::catalog::bt24_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_086::LINK_GATE;
use crate::decision::prompt::catalog::bt24_086::LINK_PICK;
use crate::decision::prompt::catalog::bt24_086::UNLINK_GATE;
use crate::decision::prompt::catalog::bt24_086::UNLINK_PICK;

/// The ＜Mind Link＞ / inherited-grant trait predicate: [X-Antibody] (canonical hyphen),
/// [DigiPolice], or [SEEKERS] — the §A7 rule-trait view.
fn witch_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_086::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_086::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_086::TRAIT_EXACT_3.matches(&d)
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.all_digimons(Filter::opponent_digimon()).is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[All Turns]` when any of your Digimon are played or digivolve → you may ＜Mind Link＞.
fn mind_link_on_enter_trigger(ctx: &Ctx) -> bool {
    !your_played_or_digivolved(ctx).is_empty()
}

fn mind_link_on_enter(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // §16-28 hosts: your matching-trait Digimon with NO Tamer among their digivolution cards.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| witch_trait(&d))
                && !crate::host_has_tamer_under(ctx.game, ctx.registry, iid)
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &LINK_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MindLink { tamer: me, host }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns]`: while the HOST carries any of the three traits → ＜Alliance＞+＜Reboot＞.
fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| witch_trait(&d))
}

/// Inherited `[End of All Turns]`: play 1 [Shuu Yulin] (alias-aware, Q5674) from this Digimon's
/// digivolution cards without paying the cost. `ctx.self_iid` is the HOST (the carrier).
fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let accept = |d: LiveCard<'_>| {
        d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
    };
    if !any_under_card(ctx, host.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&host, accept, 1, 1, &UNLINK_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsTamer {
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-086",
    name: "三叉路の魔女",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::SEEKERS],
    rule_traits: &["デジ対"],
    also_named: &["徐月鈴"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-2",
            registrations: &[3, 4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of All Turns]",
                "【お互いのターン終了時】",
                "【雙方回合結束時】",
                "【双方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of All Turns] You may play 1 [Shuu Yulin] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「徐月鈴」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「徐月鈴」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“徐月铃”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon are played or digivolve, you may ＜Mind Link＞ with 1 of your Digimon with the [X Antibody], [DigiPolice] or [SEEKERS] trait.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、特徴に「X抗体」/「デジ対」/「シーカーズ」を持つ自分のデジモン1体に≪マインドリンク≫できる。",
                "【雙方回合】我方數碼寶貝登場/進化時，可以與我方1隻擁有「X抗體」/「數對」/「追尋者」特徵的數碼寶貝《意識連結》。",
                "【双方的回合】当我方的数码宝贝登场/进化时，可以与我方1只拥有“X抗体”/“数码部队”/“SEEKERS”特征的数码宝贝《意识链接》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(mind_link_on_enter_trigger)),
                run: |ctx| mind_link_on_enter(ctx),
            },
        ),
        // Inherited [End of All Turns] = the two-effect idiom (both inherited).
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unlink(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unlink(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_grant_condition,
            grants: &[
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Reboot),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEEK: CardDef = CardDef {
        number: "T-SEEK",
        name: "Seekmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEEKERS],
        ..CardDef::EMPTY
    };
    // No matching trait — never a ＜Mind Link＞ host.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: playing a [SEEKERS] Digimon fires the box → ＜Mind Link＞ under it; the linked
    // host then has ＜Alliance＞+＜Reboot＞ from the inherited grant.
    #[test]
    fn play_triggers_mind_link_and_inherited_grants() {
        let reg = Registry::new(vec![&CARD, &SEEK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-086"]));
        g.players[0].hand = vec!["T-SEEK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Witch left the battle area (linked under the host)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SEEK"))
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("BT24-086"),
            "the Witch is the host's bottom digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, host.iid, Property::Alliance),
            "＜Alliance＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, host.iid, Property::Reboot),
            "＜Reboot＞ granted"
        );
    }

    // A played Digimon with no matching trait on the board → no host candidate, no gate.
    #[test]
    fn no_matching_host_no_gate() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-086"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&LINK_GATE) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "no [X-Antibody]/[DigiPolice]/[SEEKERS] host → no ＜Mind Link＞ offer"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Witch stayed in the battle area"
        );
    }

    // Inherited [End of All Turns]: the Witch (alias [Shuu Yulin], Q5674) plays itself back from
    // under the host as a Tamer.
    #[test]
    fn end_of_turn_unlinks_witch_back() {
        let reg = Registry::new(vec![&CARD, &SEEK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-086", "T-SEEK"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-SEEK".to_string()],
            "the host shed its under-Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT24-086".to_string()]),
            "the Witch re-entered as a Tamer instance"
        );
    }

    // [Start of Your Main Phase]: +1 only while the opponent has a Digimon.
    #[test]
    fn start_of_main_needs_opponent_digimon() {
        for (opp_has, expect) in [(true, 4), (false, 3)] {
            let reg = Registry::new(vec![&CARD, &PLAIN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding;
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT24-086"]));
            if opp_has {
                g.players[1].battle.push(inst(10, &["T-PLAIN"]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 10 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(e.committed().memory, expect, "opp_has {opp_has}");
        }
    }

    // Box coverage: [Security] (effect[0]) — the checked security card plays itself free.
    #[test]
    fn security_plays_itself_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT24-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-086")),
            "the security Tamer played itself for free"
        );
        assert!(c.players[0].security.is_empty(), "left the security stack");
    }

    // Box coverage: the inherited [End of All Turns] second half (effect[4],
    // `When::EndOfOpponentTurn`) — the Witch unlinks back to a Tamer when the OPPONENT's turn ends.
    #[test]
    fn end_of_opponent_turn_unlinks_witch_back() {
        let reg = Registry::new(vec![&CARD, &SEEK, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn is ending
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-086", "T-SEEK"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-SEEK".to_string()],
            "the host shed its under-Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT24-086".to_string()]),
            "the Witch re-entered as a Tamer instance"
        );
    }
}
