//! BT17-101 Fenriloogamon: Takemikazuchi（フェンリルガモン：建御雷神） — Digimon / Purple·Yellow / Lv.7 / DP 16000 / play 16 /
//!   Mega / Virus / [Dark Animal]/[X Antibody]/[SoC].
//! Digivolve: Purple/Yellow Lv.6: Cost 6.
//! Special Digivolution Condition: [DNA Digivolution] [Fenriloogamon] + [Kazuchimon]: Cost 0
//! Effect: [Trash] [Your Turn] When one of your level 6 Digimon with [Pulsemon] in its text is played,
//!           2 of your Digimon may DNA digivolve into this card.
//!         [When Digivolving] 1 of your opponent's Digimon gets -16000 DP for the turn. If DNA
//!           digivolving, you may set the memory to 3 on your opponent's side. Then, if a Tamer card is
//!           in this Digimon's digivolution cards, gain 1 memory and ＜Recovery +1 (Deck)＞.
//!         [When Attacking] By trashing the top card of your security stack, trash the top card of
//!           your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2900 — the `[Trash][Your Turn]` effect triggers while THIS card sits in the trash and a Lv6
//!     [Pulsemon]-text Digimon of yours is played (the `[Trash]` zone-active timing).
//!   Q4712 — the "if a Tamer is in this Digimon's digivolution cards" gain-1-memory + ＜Recovery+1＞ is
//!     INDEPENDENT of the "if DNA digivolving" set-memory-to-3 clause: you gain the memory + Recovery
//!     even if you did NOT DNA digivolve (the two `if`s are separate).
//!
//! - effect[2] `[When Attacking]`: §15-7 "by trashing your security top" (payable only with ≥1 own
//!   security) → trash the opponent's security top.
//!
//! References: §2-3-1-2.

use crate::card_query::catalog::bt17_101 as query;
use crate::cards::prelude::*;

/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_101::GROUP_FENRILOOGAMON;
use crate::decision::prompt::catalog::bt17_101::GROUP_KAZUCHIMON;

use crate::decision::prompt::catalog::bt17_101::ATK_GATE;
use crate::decision::prompt::catalog::bt17_101::DNA_GATE;
use crate::decision::prompt::catalog::bt17_101::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt17_101::DP_PICK;
use crate::decision::prompt::catalog::bt17_101::SET_MEM_GATE;

/// effect[0] `[Trash][Your Turn]` — a YOUR Lv6 [Pulsemon]-text Digimon was played.
fn trash_when_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "[Your Turn]" + "one of YOUR ... is played."
        if ctx.game.turn() != ctx.controller || player != ctx.controller {
            return false;
        }
        // "level 6 Digimon with [Pulsemon] in its text" — read the played instance's printed top.
        let is_lv6_pulsemon = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.is_level(6) && crate::card_query::catalog::bt17_101::TEXT_PULSEMON.matches(&d)
        });
        if !is_lv6_pulsemon {
            return false;
        }
        true
    })
}

fn trash_when_played(ctx: &ActivationCtx) -> RunResult {
    // This card must be in the controller's trash (the [Trash] timing).
    let Some(trash_idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    // "2 of your Digimon" = a [Fenriloogamon] (left, stacks on top §8-2-2-2) + a [Kazuchimon]
    // (right) — brackets-only §2-3-1-2 EXACT names (a [Fenriloogamon: Takemikazuchi]
    // must not fill the [Fenriloogamon] slot).
    let fenrils: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|d| ctx.matches_name(d, &query::PRINTED_1))
        .collect();
    let kazuchis: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|d| ctx.matches_name(d, &query::PRINTED_2))
        .collect();
    if fenrils.is_empty() || kazuchis.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: this trash card (a preselected sole-option target) + the [Fenriloogamon]
        // (left slot, stacks on top §8-2-2-2) + the [Kazuchimon] (right slot). The window's combos
        // exclude same-instance pairs.
        let Some((trash_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Trash,
                candidates: vec![(trash_idx, CARD.number.to_string())],
            },
            DnaSourceSlots::Slots {
                slots: [
                    fenrils.into_iter().map(DnaSourceCand::Field).collect(),
                    kazuchis.into_iter().map(DnaSourceCand::Field).collect(),
                ],
                headings: [GROUP_FENRILOOGAMON.clone(), GROUP_KAZUCHIMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolveFromTrash {
            trash_idx,
            sources,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon gets -16000 DP for the turn."
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -16000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        choose_memory_then_recover(ctx, me, dna)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            choose_memory_then_recover(ctx, me, dna)
        }))
    }
}

fn choose_memory_then_recover(ctx: &Ctx, me: Iid, dna: bool) -> RunResult {
    if dna && ctx.pick_yesno_prompt(&SET_MEM_GATE)? {
        Ok(Outcome::then_sequence(
            vec![Op::SetMemory {
                player: 1 - ctx.controller,
                value: 3,
            }],
            move |ctx, _| gain_and_recover_with_tamer(ctx, me),
        ))
    } else {
        gain_and_recover_with_tamer(ctx, me)
    }
}

fn gain_and_recover_with_tamer(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if a Tamer card is in this Digimon's digivolution cards, gain 1 memory and ＜Recovery +1＞."
    // Q4712: INDEPENDENT of the DNA clause.
    let tamer_under = ctx
        .game
        .instance(&me)
        .map(|inst| {
            inst.under_cards(ctx.registry)
                .map(|(_, d)| d)
                .any(|d| d.printed_card_type() == CardType::Tamer)
        })
        .unwrap_or(false);
    if tamer_under {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        });
        ops.push(Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        });
    }
    Ok(Outcome::Sequence(ops))
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATK_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let opp = 1 - p;

            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opp,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-101",
    name: "フェンリルガモン：建御雷神",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    // Printed "Purple/Yellow Lv.6" = OR (§4-24) → two single-colour lines (a one-line
    // `&[Purple, Yellow]` ANDs them, wrongly demanding a source that is BOTH colours).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolution] [Fenriloogamon] + [Kazuchimon]: Cost 0 — a name-only printed line (no
    // colour/level); brackets-only = §2-3-1-2 EXACT names on the index-aligned `dna_card_reqs` pair
    // (off the old bare Lv.6+Lv.6 approximation).
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: None,
        },
        right: DnaSourceSpec {
            color: None,
            level: None,
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Is("フェンリルガモン")),
        Some(DnaCardReq::Is("カヅチモン")),
    ]],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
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
                "[When Digivolving] 1 of your opponent's Digimon gets -16000 DP for the turn. If DNA digivolving, you may set the memory to 3 on your opponent's side. Then, if a Tamer card is in this Digimon's digivolution cards, gain 1 memory and ＜Recovery +1 (Deck)＞.",
                "【進化時】ターン終了まで、相手のデジモン1体をDP-16000。ジョグレス進化していたなら、メモリーを相手側の3にできる。その後、このデジモンの進化元にテイマーカードがあるなら、メモリー+1し、≪リカバリー+1《デッキ》≫。",
                "【進化時】在回合結束前，對方1隻數碼寶貝的DP值-16000。若進行合體進化，記憶體可以移動至對方的3。之後，若此數碼寶貝的進化元中有馴獸師卡，記憶體+1、並《復活+1《卡組》》。",
                "【进化时】直到回合结束为止，对方1只数码宝贝的DP-16000。若进行了合步进化，则可以将内存值移动到对方的3。此后，若此数码宝贝的进化源中存在驯兽师卡牌，则内存值+1，并《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing the top card of your security stack, trash the top card of your opponent's security stack.",
                "【アタック時】自分のセキュリティを上から1枚破棄することで、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】從我方安全區最上面廢除1張卡片，並從對方安全區最上面廢除1張卡片。",
                "【攻击时】可丢弃我方安防区最上方的1张卡牌，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Your Turn]",
                "[トラッシュ]【自分のターン】",
                "［廢卡區］【我方回合】",
                "[废弃区]【我方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [Your Turn] When one of your level 6 Digimon with [Pulsemon] in its text is played, 2 of your Digimon may DNA digivolve into this card.",
                "[トラッシュ]【自分のターン】「パルスモン」の記述があるLv.6の自分のデジモンが登場したとき、自分のデジモン2体でこのカードにジョグレス進化できる。",
                "［廢卡區］【我方回合】我方有記載「脈衝獸」Lv.6的數碼寶貝登場時，可將我方2隻數碼寶貝合體進化成這張卡片。",
                "[废弃区]【我方的回合】当我方记述有“脉冲兽”的Lv.6数码宝贝登场时，可以将我方的2只数码宝贝合步进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trash_when_played_trigger)),
                run: |ctx| trash_when_played(ctx),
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour so a
        // mono-colour source qualifies. A one-line `&[X, Y]` ANDs them (reverting this split fails).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    #[test]
    fn x_antibody_trait_is_hyphenated() {
        // Canonical [X Antibody] trait string is hyphenated ("X-Antibody"); the space form is a
        // silent no-op against every `base_traits` X-Antibody filter (130-file convention).
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // A Lv6 [Pulsemon]-text Digimon (BT17-040 Kazuchimon is in the static list). Used as the
    // "played" trigger AND as a DNA source named [Kazuchimon].
    static KAZUCHI: CardDef = CardDef {
        number: "BT17-040", // Kazuchimon — Lv6 [Pulsemon]-text + name-contains "Kazuchimon"
        name: "カヅチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // The [Fenriloogamon] DNA source (BT17-069, a Lv6 [Pulsemon]-text card).
    static FENRIL: CardDef = CardDef {
        number: "BT17-069",
        name: "フェンリルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn dna_line_is_the_exact_name_pair_cost0() {
        // The printed line names only the two Digimon — no colour/level on the sides;
        // brackets-only = exact names.
        assert!(CARD.dna.iter().all(|r| r.cost == 0
            && r.left.color.is_none()
            && r.left.level.is_none()
            && r.right.color.is_none()
            && r.right.level.is_none()));
        assert_eq!(
            CARD.dna_card_reqs,
            &[[
                Some(DnaCardReq::Is("フェンリルガモン")),
                Some(DnaCardReq::Is("カヅチモン")),
            ]]
        );
    }

    // Regression: the STANDARD DNA path requires the exact [Fenriloogamon] +
    // [Kazuchimon] names — two wrong-named Lv.6s (the old bare Lv.6+Lv.6 shape) are rejected, a
    // [Fenriloogamon: Takemikazuchi] does NOT fill the [Fenriloogamon] side (contains ≠ exact),
    // and the named pair fuses in EITHER §8-2-2 order. Revert `dna_card_reqs` to `&[]` (sides back
    // to Lv.6/Lv.6) → the wrong-named pair fuses; revert `Is` to `Contains` → the Takemikazuchi
    // fills the side → this fails.
    #[test]
    fn standard_dna_requires_the_exact_printed_names() {
        static TAKEMI: CardDef = CardDef {
            number: "T-TAKE",
            name: "フェンリルガモン：建御雷神",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(16000),
            play_cost: CardNumber::new(16),
            ..CardDef::EMPTY
        };
        static ANON6: CardDef = CardDef {
            number: "T-A6",
            name: "Anon6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KAZUCHI, &FENRIL, &TAKEMI, &ANON6, &FILL]);
        // Drives a run to completion so a WRONGLY-accepted fusion cannot hide behind a pending
        // decision (`committed()` on a stalled run is the pre-action state — a vacuous pass).
        fn drain(e: &mut Engine, mut r: StepResult) -> StepResult {
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(false))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            r
        }
        // Negative 1: two wrong-named Lv.6s (the old approximation's accepted shape).
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-A6"]));
        g.players[0].battle.push(inst(2, &["T-A6"]));
        g.players[0].hand = vec!["BT17-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let r = drain(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT17-101".to_string()),
            "a wrong-named Lv.6+Lv.6 pair no longer satisfies the named line"
        );
        // Negative 2 (exact vs contains): a [Fenriloogamon: Takemikazuchi] + [Kazuchimon] pair is
        // rejected — the brackets-only [Fenriloogamon] side is an EXACT name.
        let mut g2 = game();
        g2.players[0].battle.push(inst(1, &["T-TAKE"]));
        g2.players[0].battle.push(inst(2, &["BT17-040"]));
        g2.players[0].hand = vec!["BT17-101".into()];
        g2.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let r2 = drain(&mut e2, r2);
        assert_eq!(r2, StepResult::Idle);
        assert!(
            e2.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT17-101".to_string()),
            "[Fenriloogamon: Takemikazuchi] does not fill the exact [Fenriloogamon] side"
        );
        // Positive + §8-2-2 either-order: Kazuchimon listed FIRST, Fenriloogamon second.
        let mut g3 = game();
        g3.players[0].battle.push(inst(1, &["BT17-040"]));
        g3.players[0].battle.push(inst(2, &["BT17-069"]));
        g3.players[0].hand = vec!["BT17-101".into()];
        g3.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e3 = Engine::new(g3, &reg);
        let mut r3 = e3.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r3 == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r3 = match e3.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e3.answer_choice(Answer::Bool(false))
                } // decline set-memory
                DecisionKind::ChooseDigimon { options, .. } => {
                    e3.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e3.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e3.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e3.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-101")),
            "[Kazuchimon]+[Fenriloogamon] fuses in the swapped §8-2-2 order"
        );
    }

    // [Trash][Your Turn]: a Lv6 [Pulsemon]-text Digimon is played → DNA-digivolve a [Fenriloogamon] +
    // a [Kazuchimon] INTO this trash card.
    #[test]
    fn trash_trigger_dna_digivolves_into_this_from_trash() {
        let reg = Registry::new(vec![&CARD, &KAZUCHI, &FENRIL, &TAMER, &FILL]);
        let mut g = game();
        // Two field DNA sources: a Fenriloogamon (iid 1) + a Kazuchimon (iid 2).
        g.players[0].battle.push(inst(1, &["BT17-069"]));
        g.players[0].battle.push(inst(2, &["BT17-040"]));
        // This card sits in the trash (the [Trash] timing).
        g.players[0].trash = vec!["BT17-101".into()];
        // The played Lv6 [Pulsemon]-text Digimon (the trigger).
        g.players[0].hand = vec!["BT17-040".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5]; // §8-2 DNA draw + Recovery
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                // The one DNA window: this trash card + the Fenriloogamon + the Kazuchimon.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT17-101",
                    &["BT17-069", "BT17-040"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-101")),
            "the two sources DNA-digivolved into this card from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT17-101"),
            "this card left the trash"
        );
    }

    // A Purple·Yellow Lv6 source that satisfies BT17-101's printed "PurpleYellow Lv.6" digivolve line
    // (the real BT17-069 is Purple·Red, so it only meets the line via the DNA route / a colour grant).
    static PY_LV6: CardDef = CardDef {
        number: "T-PY6",
        name: "PurpleYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: -16000 DP to an opponent Digimon; with a Tamer under → +1 mem + Recovery.
    #[test]
    fn dna_applies_dp_before_memory_choice_and_decline_keeps_recovery() {
        // Synthetic named sources reuse this module's legal DNA fixture.
        let reg = Registry::new(vec![&CARD, &KAZUCHI, &FENRIL, &OPP, &TAMER, &FILL]);
        for accept in [false, true] {
            let mut g = game();
            g.memory = 5;
            g.players[0].battle = vec![inst(1, &["T-TMR", "BT17-069"]), inst(2, &["BT17-040"])];
            g.players[0].hand = vec!["BT17-101".into()];
            g.players[0].deck = vec!["T-FILL".into(); 5];
            g.players[1].battle.push(inst(10, &["T-OPP"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            });
            let mut saw_memory = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        e.answer_choice(Answer::Iids(vec![options[0]]))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&SET_MEM_GATE) =>
                    {
                        saw_memory = true;
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 0);
                        assert!(
                            e.game().players[1].battle.iter().any(|i| i.iid == 10),
                            "0-DP rule deletion waits until this effect finishes"
                        );
                        assert!(
                            e.game().players[0].security.is_empty(),
                            "Recovery has not run yet"
                        );
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert!(saw_memory);
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.committed().memory, if accept { -2 } else { 6 });
            assert_eq!(e.committed().players[0].security.len(), 1);
            assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        }
    }

    #[test]
    fn when_digivolving_debuffs_and_tamer_under_gains_and_recovers() {
        let reg = Registry::new(vec![&CARD, &PY_LV6, &OPP, &TAMER, &FILL]);
        let mut g = game();
        // The carrier with a Tamer card buried (so the Q4712 clause fires); it digivolves into this.
        g.players[0].battle.push(inst(1, &["T-TMR", "T-PY6"]));
        g.players[0].hand = vec!["BT17-101".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // A normal digivolve (not DNA) — the Lv6→Lv7 line cost 6.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "normal digivolution pays 6 then gains 1");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].trash.iter().any(|card| card == "T-OPP"));
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived"
        );
        // -16000 to a 13000-DP Digimon = -3000, floored to 0 by §2-5-3 (effective DP never negative).
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            0,
            "opponent got -16000 DP (floored at 0)"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "Q4712: a Tamer under → ＜Recovery +1＞ fired (independent of the DNA clause)"
        );
    }

    // §15-7-5: your own security can pay, so the gate is offered even with the opponent's security
    // stack already empty — your top really is trashed and the opponent half finds nothing.
    #[test]
    fn the_attack_gate_is_offered_with_an_empty_opponent_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = game();
        let mut atk = inst(1, &["BT17-101"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        // p1 has an EMPTY security stack; attack their Digimon so the empty stack is not a win.
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&ATK_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATK_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — your security can pay");
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "your own security top really was trashed as the cost"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box2 [When Attacking]: by trashing your security top, trash the opponent's security top.
    #[test]
    fn when_attacking_trades_security_tops() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = game();
        let mut atk = inst(1, &["BT17-101"]);
        atk.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(atk);
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "your own security top was trashed as the cost"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the opponent's security top was trashed"
        );
    }
}
