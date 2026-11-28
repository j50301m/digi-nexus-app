//! EX12-003 Kapurimon（カプリモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser]/[ME].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [All Turns] When any of your [ME] trait Digimon would leave the battle area other than by
//!   your effects, 1 of them and any of your other Digimon may DNA digivolve into an [ME] trait
//!   Digimon card in the hand.
//! [Security] (none)
//! Q&A: Q6724/Q6725 — the DNA requirements are NOT waived (only [DNA Digivolve]-printing cards,
//!   only spec-matching sources); Q6726 — "other" = any Digimon that is not the leaving [ME]
//!   one; Q6727 — the result is a NEW Digimon and does not leave.
//!
//! - Q6724/Q6725: the leaving Digimon and its partner must satisfy the chosen DNA requirement.
//!
//! - Q6727: the successful DNA replaces the leave; its sources do not leave the battle area.
//!
//! References: Q4318, Q4319.

use crate::card_query::catalog::ex12_003 as query;
use crate::cards::prelude::*;

/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_003::GROUP_LEAVER;
use crate::decision::prompt::catalog::ex12_003::GROUP_OTHER_DIGIMON;

use crate::decision::prompt::catalog::ex12_003::DNA_GATE;
use crate::decision::prompt::catalog::ex12_003::DNA_SET_PROMPT;

/// inherited `[All Turns]`: one of your [ME] Digimon would leave other than by your effects →
/// it and one other Digimon may DNA digivolve into an [ME] hand card (replacing the leave).
fn on_me_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let leavers: Vec<Iid> = members
        .iter()
        .filter(|m| {
            m.by_player != Some(ctx.controller)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && d.matches_trait(&query::TRAIT_EXACT_ME)
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    if leavers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let partners = ctx.all_digimons(Filter::your_digimon());
    // Hand candidates: [ME] trait Digimon cards printing [DNA Digivolve] (Q6724). The window's
    // `valid` predicate keeps only (target, leaver, partner) sets whose req is satisfied by
    // (leaver, partner) (Q6725) — a target with no legal partner is pruned entirely.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let d = ctx.registry.get(c)?;
            if d.printed_card_type() != CardType::Digimon
                || d.dna().is_empty()
                || !crate::card_query::catalog::ex12_003::TRAIT_EXACT_ME.matches(&d)
            {
                return None;
            }
            Some((i, c.clone()))
        })
        .collect();
    let set_ok = |t: usize, a: &DnaSourceCand, b: &DnaSourceCand| -> bool {
        let DnaSourceCand::Field(a) = a else {
            return false;
        };
        let DnaSourceCand::Field(b) = b else {
            return false;
        };
        cands.get(t).is_some_and(|(index, _)| {
            ctx.effect_dna_from_hand_available(*index, [a.clone(), b.clone()])
        })
    };
    let any_set = (0..cands.len()).any(|t| {
        leavers.iter().any(|a| {
            partners.iter().any(|b| {
                set_ok(
                    t,
                    &DnaSourceCand::Field(a.clone()),
                    &DnaSourceCand::Field(b.clone()),
                )
            })
        })
    });
    if !any_set {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand target + the leaver (a preselected sole-option slot showing the
        // whole set) + the legal partner.
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: cands.clone(),
            },
            DnaSourceSlots::Slots {
                slots: [
                    leavers.iter().cloned().map(DnaSourceCand::Field).collect(),
                    partners.iter().cloned().map(DnaSourceCand::Field).collect(),
                ],
                headings: [GROUP_LEAVER.clone(), GROUP_OTHER_DIGIMON.clone()],
            },
            Some(&set_ok),
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        // The DNA consumes the leaver into a NEW instance — a leave replacement (Q6727).
        Ok(Outcome::dna_field_replacement(hand_idx, sources))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-003",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::ME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When any of your [ME] trait Digimon would leave the battle area other than by your effects, 1 of them and any of your other Digimon may DNA digivolve into an [ME] trait Digimon card in the hand.",
            "【お互いのターン】特徴「ME」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、そのデジモン1体と他の自分のデジモンで手札の特徴「ME」を持つデジモンカードにジョグレス進化できる。",
            "【雙方回合】我方擁有「ME」特徵的數碼寶貝因我方效果以外的原因離開戰鬥區時，可將1隻該數碼寶貝和我方其他數碼寶貝，合體進化成手牌中擁有「ME」特徵的數碼寶貝卡。",
            "【双方的回合】当我方拥有“ME”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可以将其中的1只数码宝贝和我方其它数码宝贝合步进化成手牌中拥有“ME”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_me_would_leave(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [ME] leaver (black Lv.3 — the left DNA source), carrying Kapurimon.
    static MELEAVER: CardDef = CardDef {
        number: "T-MELEAVER3",
        name: "T-MELEAVER3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // The other DNA source (red Lv.3, no trait requirement — Q6726).
    static PARTNER: CardDef = CardDef {
        number: "T-PARTNER3",
        name: "T-PARTNER3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [ME] DNA target in hand (black Lv.3 + red Lv.3: cost 0).
    static MEDNA: CardDef = CardDef {
        number: "T-MEDNA3",
        name: "T-MEDNA3",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ME],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // An [ME] Digimon WITHOUT [DNA Digivolve] — never offered (Q6724).
    static MEPLAIN: CardDef = CardDef {
        number: "T-MEPLAIN3",
        name: "T-MEPLAIN3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL3",
        name: "T-FILL3",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1 (an OPPONENT effect from p0's view).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL3",
        name: "T-OPPDEL3",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] deletes p0's OWN iid 1 (a "your effect" leave — never fires).
    static SELF_DELETER: CardDef = CardDef {
        number: "T-SELFDEL3",
        name: "T-SELFDEL3",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &MELEAVER,
            &PARTNER,
            &MEDNA,
            &MEPLAIN,
            &FILL,
            &OPP_DELETER,
            &SELF_DELETER,
        ])
    }

    // An opponent effect would delete the [ME] Digimon → DNA rescue: the leaver + the partner
    // merge into the hand [ME] card; nothing reaches the trash (Q6727 — it never leaves).
    #[test]
    fn opponent_effect_leave_is_replaced_by_dna() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0]
            .battle
            .push(inst(1, &["EX12-003", "T-MELEAVER3"]));
        g.players[0].battle.push(inst(2, &["T-PARTNER3"]));
        g.players[0].hand = vec!["T-MEDNA3".into()];
        g.players[0].deck = vec!["T-FILL3".into(); 2]; // the §8-2-3 DNA draw
        g.players[1].battle.push(inst(10, &["T-OPPDEL3"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 10 }),
            StepResult::AwaitDecision,
            "the DNA gate pauses"
        );

        // The one DNA window: [T-MEDNA3 (target), T-MELEAVER3 (the fixed leaver slot),
        // T-PARTNER3 (the partner)] — one grouped answer selects the whole set.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-MEDNA3"))
            .expect("the DNA result is on the field");
        assert!(result.stack().iter().any(|x| x == "T-MELEAVER3"));
        assert!(result.stack().iter().any(|x| x == "T-PARTNER3"));
        assert!(result.stack().iter().any(|x| x == "EX12-003"));
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MELEAVER3"),
            "Q6727: the leaver never left the battle area"
        );
    }

    // A leave caused by YOUR OWN effect never fires the box.
    #[test]
    fn own_effect_leave_gets_no_offer() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["EX12-003", "T-MELEAVER3"]));
        g.players[0].battle.push(inst(2, &["T-PARTNER3"]));
        g.players[0].battle.push(inst(3, &["T-SELFDEL3"]));
        g.players[0].hand = vec!["T-MEDNA3".into()];
        g.players[0].deck = vec!["T-FILL3".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 3 }),
            StepResult::Idle,
            "\"other than by your effects\" — no gate for an own-effect deletion"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MELEAVER3"),
            "the deletion went through"
        );
    }

    // A hand [ME] card WITHOUT [DNA Digivolve] is never offered (Q6724) — the deletion proceeds.
    #[test]
    fn dna_less_hand_card_is_not_offered() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0]
            .battle
            .push(inst(1, &["EX12-003", "T-MELEAVER3"]));
        g.players[0].battle.push(inst(2, &["T-PARTNER3"]));
        g.players[0].hand = vec!["T-MEPLAIN3".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL3"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 10 }),
            StepResult::Idle,
            "no [DNA Digivolve] candidate → no gate"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "T-MELEAVER3"));
    }

    #[test]
    fn an_ineligible_dna_partner_is_never_offered() {
        for restricted in [false, true] {
            let reg = registry();
            let mut g = game();
            g.turn = 1;
            g.players[0]
                .battle
                .push(inst(1, &["EX12-003", "T-MELEAVER3"]));
            let mut partner = inst(
                2,
                &[if restricted {
                    "T-PARTNER3"
                } else {
                    "T-MELEAVER3"
                }],
            );
            if restricted {
                partner.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::Permanent,
                ));
            }
            g.players[0].battle.push(partner);
            g.players[0].hand = vec!["T-MEDNA3".into()];
            g.players[1].battle.push(inst(10, &["T-OPPDEL3"]));
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 10 }),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card == "T-MELEAVER3")
            );
            assert!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card == "T-MEDNA3")
            );
        }
    }
}
