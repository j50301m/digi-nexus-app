//! EX5-059 Dobermon (X Antibody)（ドーベルモンX抗体） — Digimon / Purple / Lv.4 / DP 4000 / play 5 / Champion / Virus /
//!   [Dark Animal]·[X-Antibody].
//! Digivolve: Purple Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] [Dobermon]: Cost 0.
//! [Effect]
//!   [On Play] 1 of your Digimon gains ＜Retaliation＞ until the end of your opponent's turn.
//!   [When Digivolving] ＜Draw 1＞. Then, trash 1 card in your hand. If [Dobermon] or [X Antibody] is
//!     in this Digimon's digivolution cards, activate this Digimon's [On Play] effects.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When an effect plays one of your Digimon, gain 1 memory.
//! [Security] (none)
//!
//! References: Q1827, Q3650, §2-3-1-2, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_059::RETALIATION_PICK;

/// Whether a card NAMED [Dobermon] or NAMED [X Antibody] is among `me`'s digivolution cards (self
/// under-cards).
///
/// BOTH brackets are bare — "If [Dobermon] or [X Antibody] is in this Digimon's digivolution cards"
/// — so both are §2-3-1-2 exact NAME references (alias-aware), NOT §2-3-1-3 "in its name" substrings
/// (contrast this card's OWN name, "ドーベルモンX抗体", which the bare [Dobermon] therefore does
/// not match). Per Q1827 a card carrying the [X-Antibody] TRAIT does not satisfy [X Antibody] either.
fn dobermon_or_xab_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex5_059::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex5_059::NAME_EXACT_2)
}

/// `[On Play]`: grant 1 of your Digimon ＜Retaliation＞ until the end of your opponent's turn.
fn on_play_grant_retaliation(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RETALIATION_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Retaliation,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[When Digivolving]`: ＜Draw 1＞ + trash 1, then re-activate the [On Play] if the condition holds.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |ctx, _applied| {
            let ops = trash_one_in_hand(ctx)?;
            if ops.is_empty() {
                activate_after_trash(ctx, me)
            } else {
                Ok(Outcome::then_sequence(ops, move |ctx, _| {
                    activate_after_trash(ctx, me)
                }))
            }
        },
    ))
}

fn activate_after_trash(ctx: &Ctx, me: Iid) -> RunResult {
    Ok(if dobermon_or_xab_in_digivolution(ctx, me.clone()) {
        Outcome::Sequence(vec![Op::ActivateEffectBox {
            target_iid: me,
            invocation: EffectInvocation {
                as_this_effect: None,

                all_boxes: true,
                under_card: None,
                optional: false,
            },
            when: When::OnPlay,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }])
    } else {
        Outcome::Nothing
    })
}

/// Inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect` (OWN side): gain 1 memory.
fn inherited_own_played_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-059",
    name: "ドーベルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Dobermon]: Cost 0 (bare-bracket name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ドーベルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect plays one of your Digimon, gain 1 memory.",
                "【自分のターン】［ターンに1回］効果で自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的数码宝贝因效果而登场时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your Digimon gains ＜Retaliation＞ until the end of your opponent's turn.",
                "【登場時】相手のターン終了まで、自分のデジモン1体は≪道連れ≫を得る。",
                "【登場時】在對方回合結束前，我方1隻數碼寶貝獲得《同行》。",
                "【登场时】直到对方的回合结束为止，我方的1只数码宝贝获得《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞. Then, trash 1 card in your hand. If [Dobermon] or [X Antibody] is in this Digimon's digivolution cards, activate this Digimon's [On Play] effects.",
                "【進化時】≪1ドロー≫。その後、自分の手札を1枚破棄する。このデジモンの進化元に「ドーベルモン」/「X抗体」があるなら、このデジモンの【登場時】効果を発揮する。",
                "【進化時】《1抽》。之後，廢除我方手牌1張。若此數碼寶貝的進化元中有「杜賓犬獸」/「X抗體」，發揮此數碼寶貝的【登場時】效果。",
                "【进化时】《抽1张卡》。此后，丢弃我方的1张手牌。若此数码宝贝的进化源中存在“杜宾犬兽”/“X抗体”，则发动此数码宝贝的【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant_retaliation(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_own_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 named "Dobermon" — the [Dobermon] cost-0 source AND a [Dobermon]-name digivolution card.
    static DOBER3: CardDef = CardDef {
        number: "T-DOB3",
        name: "ドーベルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    // A plain purple Lv.3 (via the cost-2 line) — no [Dobermon]/[X Antibody] under-card.
    static PLAIN3: CardDef = CardDef {
        number: "T-PL3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture (sits as a bottom digivolution card).
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: the [X-Antibody] TRAIT but named neither [Dobermon] nor [X Antibody] — the
    // §2-3-1-2 NEGATIVE fixture (Q1827).
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A real sibling name that CONTAINS "Dobermon" without BEING it — this very card, "Dobermon
    // (X Antibody)". It also carries the [X-Antibody] trait, so it is the joint counter-example:
    // neither §2-3-1-3 substring nor the trait satisfies the two BARE brackets.
    static DOBER_X: CardDef = CardDef {
        number: "T-DOBX",
        name: "ドーベルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ドーベルモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // A [Main] helper that plays the controller's hand card 0 for free — the "an effect plays one
    // of your Digimon" trigger the inherited box listens for.
    static DEALER: CardDef = CardDef {
        number: "T-DEAL",
        name: "Dealermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited box (effect index 2): while Dobermon X is a digivolution card, an effect playing one
    // of YOUR Digimon on YOUR turn gains 1 memory.
    #[test]
    fn inherited_own_digimon_played_by_effect_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FILL, &DEALER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-059", "T-PL3"])); // buried Dobermon X
        g.players[0].battle.push(inst(2, &["T-DEAL"])); // the effect that plays a Digimon
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FILL")),
            "the effect played the hand Digimon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "the buried Dobermon X's inherited box gained 1 memory"
        );
    }

    // [When Digivolving] from a [Dobermon] Lv.3: ＜Draw 1＞ + trash 1, then the [On Play] re-activates
    // (a [Dobermon] digivolution card is present) → grant ＜Retaliation＞. Revert-proof: a plain source
    // (no matching under-card) does NOT re-activate the [On Play].
    #[test]
    fn digivolving_from_dobermon_reactivates_on_play() {
        let reg = Registry::new(vec![&CARD, &DOBER3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DOB3"])); // the [Dobermon] source
        g.players[0].hand = vec!["EX5-059".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // [Dobermon] source satisfies cost-0 / cost-2 lines → pick the cost-0 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "trashed exactly 1 hand card");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "the re-activated [On Play] granted ＜Retaliation＞"
        );
    }

    // [When Digivolving] from a PLAIN source: draw/trash but the [On Play] does NOT re-activate.
    #[test]
    fn digivolving_from_plain_source_no_reactivation() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PL3"]));
        g.players[0].hand = vec!["EX5-059".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "still trashed 1 hand card");
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "no [Dobermon]/[X Antibody] under-card → the [On Play] did not re-activate"
        );
    }

    /// Digivolve EX5-059 onto a base whose stack is `base` (bottom-up) and report whether the
    /// re-activated `[On Play]` granted ＜Retaliation＞ (i.e. whether the dv-card condition held).
    fn reactivates_on_play_over(reg: &Registry, base: &[&str]) -> bool {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, base));
        g.players[0].hand = vec!["EX5-059".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "the digivolve body ran");
        crate::has_keyword(c, reg, 1, Property::Retaliation)
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the bracket → the [On Play] re-activates.
    #[test]
    fn x_antibody_named_under_card_reactivates_on_play() {
        let reg = Registry::new(vec![&CARD, &XA_NAMED, &PLAIN3, &FILL]);
        assert!(
            reactivates_on_play_over(&reg, &["T-XANAME", "T-PL3"]),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Dobermon] nor [X Antibody]) does NOT satisfy the bracket → no re-activation.
    #[test]
    fn x_antibody_trait_only_under_card_does_not_reactivate_on_play() {
        let reg = Registry::new(vec![&CARD, &XA_TRAIT_ONLY, &FILL]);
        assert!(
            !reactivates_on_play_over(&reg, &["T-XATRAIT"]),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // Both brackets are §2-3-1-2 EXACT: an under-card named "ドーベルモンX抗体" is neither
    // [Dobermon] nor [X Antibody] (and its [X-Antibody] TRAIT does not help — Q1827).
    #[test]
    fn dobermon_x_antibody_named_under_card_does_not_reactivate_on_play() {
        let reg = Registry::new(vec![&CARD, &DOBER_X, &PLAIN3, &FILL]);
        assert!(
            !reactivates_on_play_over(&reg, &["T-DOBX", "T-PL3"]),
            "[Dobermon] is an exact name reference, so [Dobermon (X Antibody)] does not satisfy it"
        );
    }

    // [On Play] on a normal play-from-hand: grant 1 of your Digimon ＜Retaliation＞.
    #[test]
    fn on_play_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // an existing Digimon to receive the grant
        g.players[0].hand = vec!["EX5-059".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "the chosen Digimon gained ＜Retaliation＞"
        );
    }
}
