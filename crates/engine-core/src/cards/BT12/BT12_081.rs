//! BT12-081 Astamon（アスタモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7
//! digivolve: Purple Lv.4 cost 3; [Special Digivolution Condition] [Digivolve] 5 from [Psychemon] /
//!   3 from yellow, green, or purple Lv.4 w/＜Save＞ text
//! Form: Ultimate · Attribute: Virus · Traits: [Wizard]
//! [Effect]
//!   [When Digivolving] You may play 1 level 4 or lower Digimon card with ＜Save＞ in its text from
//!     under one of your Tamers without paying the cost. If this Digimon has 4 or more digivolution
//!     cards, it may digivolve into [Quartzmon] in your hand or under one of your Tamers and reduce
//!     the digivolution cost by 3 INSTEAD.
//!   [Inherited][When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! Astamon references Save in a condition; it does not itself print the Save keyword.

use crate::card_query::catalog::bt12_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_081::PLAY_SAVE_GATE;
use crate::decision::prompt::catalog::bt12_081::PLAY_SAVE_PICK;
use crate::decision::prompt::catalog::bt12_081::QUARTZMON_SOURCE_PICK;

/// A Lv.4-or-lower Digimon card that prints ＜Save＞ (§4-23).
fn save_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt12_081::SAVE_TEXT.matches(&d)
}

fn is_quartzmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

fn quartzmon_sources(ctx: &Ctx, me: Iid) -> Vec<(SelectionSource, CardId)> {
    let mut out: Vec<(SelectionSource, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt12_081::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_quartzmon,
    ) {
        if let Some(card) = ctx.game.own_hand().get(i) {
            out.push((SelectionSource::Hand(i), card.clone()));
        }
    }
    for (host, position) in ctx.under_tamer_digivolution_candidates(&me, is_quartzmon) {
        if let Some(card) = ctx.game.instance(&host).and_then(|inst| {
            inst.under_cards_with_ids(ctx.registry)
                .find(|(i, _, _)| *i == position)
                .map(|(_, id, _)| id)
        }) {
            out.push((SelectionSource::Under { host, position }, card.to_owned()));
        }
    }
    out
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The "instead" alternative: ≥4 digivolution cards AND a reachable [Quartzmon] digivolve source.
    let undercount = digivolution_card_count(ctx.game, &me);
    if undercount >= 4 {
        let qsrc = quartzmon_sources(ctx, me.clone());
        if !qsrc.is_empty() {
            let sources: Vec<_> = qsrc.iter().map(|(source, _)| source.clone()).collect();
            let Some(source) = ctx
                .choose_card_sources_prompt(&sources, (0, 1), &QUARTZMON_SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return play_save_from_under_tamer(ctx);
            };
            return Ok(Outcome::Sequence(vec![match source {
                SelectedSource::Hand(hand_index) => Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: me,
                    hand_index,
                    payment: Payment::PrintedCost { discount: 3 },
                    requirements: crate::effect_evolution::catalog::bt12_081::RESPECT.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
                SelectedSource::Under(card) => Op::DigivolveFromUnderTamer {
                    target: me,
                    card,
                    payment: Payment::PrintedCost { discount: 3 },
                },
                SelectedSource::Trash(_) | SelectedSource::Link { .. } => {
                    return play_save_from_under_tamer(ctx);
                }
            }]));
        }
    }
    // Default: "you may play 1 Lv≤4 ＜Save＞-text Digimon from UNDER a Tamer without paying the cost."
    play_save_from_under_tamer(ctx)
}

/// The under-Tamer-only free play of a Lv≤4 ＜Save＞-text Digimon (gated). An under-Tamer-only variant
/// of `gated_free_play_from_hand_or_under_tamer` (Astamon plays from UNDER a Tamer only, not hand).
fn play_save_from_under_tamer(ctx: &ActivationCtx) -> RunResult {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if save_le4_digimon(d) {
                cands.push((inst.iid(), idx, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_SAVE_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_SAVE_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][Once Per Turn]`: if this Digimon "has ＜Save＞ in its text" (§4-23-3:
/// the WHOLE stack — top + every digivolution card), ＜Draw 1＞.
fn inherited_save_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing);
    }
    // §4-23-2: "このデジモンに≪セーブ≫の記述がある" is its TOP card's own print.
    if !crate::card_query::catalog::bt12_081::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-081",
    name: "アスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::WIZARD],
    digivolve: &[
        // Printed Purple Lv.4 line (oracle digivolve cost = 3 from a purple Lv.4).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "5 from [Psychemon]" — a name-EXACT line.
        DigivolveReq {
            name_exact: Some("サイケモン"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // "3 from yellow/green/purple Lv.4 w/＜Save＞ text" — three colour OR lines, prints_save.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 4 or lower Digimon card with ＜Save＞ in its text from under one of your Tamers without paying the cost. If this Digimon has 4 or more digivolution cards, it may digivolve into [Quartzmon] in your hand or under one of your Tamers and reduce the digivolution cost by 3 instead.",
                "【進化時】自分のテイマーの下から≪セーブ≫の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。このデジモンの進化元が4枚以上あるとき、代わりに、このデジモンは自分の手札かテイマーの下の「クオーツモン」に、支払う進化コスト-3して進化できる。",
                "【進化時】從我方馴獸師下面，1張有記載《儲存》Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。此數碼寶貝的進化元卡有4張以上時，則替換成此數碼寶貝可以耗費進化消耗值-3進化成我方手牌或馴獸師下面的「晶界獸」。",
                "【进化时】可以从我方驯兽师的下方，不支付费用登场1张记述有《保存》且等级不高于Lv.4的数码宝贝卡牌。当此数码宝贝持有4张或更多进化源时，可以改为将此数码宝贝进化成我方手牌中或驯兽师下方的“晶界兽”，需支付的进化费用-3。",
            ),
        },
    ],
    effects: &[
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_save_draw(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE3: CardDef = CardDef {
        number: "T-SAVE3",
        name: "Save3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    // [Quartzmon]: a Mega digivolving from a Purple Lv.5 source — so its line accepts Astamon's
    // (now Lv.5) top, which is what the [When Digivolving] "digivolve into [Quartzmon]" branch checks.
    static QUARTZMON: CardDef = CardDef {
        number: "T-QZ",
        name: "クオーツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SRC_LV3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolve_lines() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD),
            "its own printed requirement line shows the ≪セーブ≫ icon (§4-23-1)"
        );
        // Astamon is Lv.5 (Ultimate) — it digivolves FROM Lv.4 sources; the card's own level is 5.
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.digivolve.len(), 5);
        // Printed Purple Lv.4 line costs 3 (oracle), not 1.
        assert_eq!(CARD.digivolve[0].colors, &[Color::Purple]);
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert_eq!(CARD.digivolve[1].name_exact, Some("サイケモン"));
        assert_eq!(CARD.digivolve[1].cost, 5);
        assert!(CARD.digivolve[2].prints_save);
        assert_eq!(CARD.digivolve[2].colors, &[Color::Yellow]);
    }

    // A purple Lv.4 source for digivolving into Astamon (the printed Purple Lv.4 cost-3 line).
    static PL4: CardDef = CardDef {
        number: "T-PL4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] default (<4 undercards): play a Lv≤4 ＜Save＞ Digimon from under a Tamer free.
    #[test]
    fn when_digivolving_plays_save_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SAVE3, &PL4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        // A purple Lv.4 source to digivolve into Astamon (the printed cost-3 line). Result has just 1
        // digivolution card → the [Quartzmon] alternative is NOT offered, so the default play runs.
        g.players[0].battle.push(inst(1, &["T-PL4"]));
        g.players[0].battle.push(inst(2, &["T-SAVE3", "T-TAM"])); // Save3mon stored UNDER the Tamer top
        g.players[0].hand = vec!["BT12-081".into()];
        g.players[0].deck = vec!["T-PL4".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Save3mon entered the field as a fresh Digimon (played from under the Tamer).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SAVE3")),
            "the ＜Save＞ Digimon was played from under the Tamer"
        );
        // The Tamer no longer carries it.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the under-Tamer Save card left the Tamer's stack"
        );
    }

    #[test]
    fn declining_even_the_only_quartzmon_keeps_the_save_play_available() {
        for copies in [1, 2] {
            let reg = Registry::new(vec![&CARD, &QUARTZMON, &PL4, &SRC_LV3, &TAMER, &SAVE3]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0]
                .battle
                .push(inst(1, &["T-S3", "T-S3", "T-S3", "T-PL4"]));
            g.players[0].battle.push(inst(2, &["T-SAVE3", "T-TAM"]));
            g.players[0].hand = vec!["BT12-081".into()];
            g.players[0].hand.extend(vec!["T-QZ".into(); copies]);
            g.players[0].deck = vec!["T-S3".into(); 3];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, min: 0, max: 1, .. } if options.len() == copies)
            );
            let mut result = e.answer_choice(Answer::Indices(vec![]));
            let mut saw_save = false;
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(PLAY_SAVE_PICK.text())
                        );
                        saw_save = true;
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    ref other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_save);
            let g = e.committed();
            assert_eq!(g.memory, 7, "only Astamon's evolution cost was paid");
            assert_eq!(
                g.players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == "T-QZ")
                    .count(),
                copies
            );
            assert_eq!(
                g.players[0].battle[0].stack_top().map(String::as_str),
                Some("BT12-081")
            );
            assert!(
                g.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-SAVE3"))
            );
        }
    }

    // [When Digivolving] alt: with ≥4 undercards + a [Quartzmon] in hand, digivolve into it (cost −3).
    #[test]
    fn when_digivolving_into_quartzmon_with_four_undercards() {
        let reg = Registry::new(vec![&CARD, &QUARTZMON, &PL4, &SRC_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 100;
        // A purple Lv.4 top carrying 3 digivolution cards; digivolving Astamon onto it → the result
        // (Astamon top) has 4 digivolution cards, satisfying the ≥4 condition.
        g.players[0]
            .battle
            .push(inst(1, &["T-S3", "T-S3", "T-S3", "T-PL4"]));
        g.players[0].hand = vec!["BT12-081".into(), "T-QZ".into()];
        g.players[0].deck = vec!["T-S3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut offered_q = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards {
                    options, min: 0, ..
                } => {
                    assert_eq!(options, vec!["T-QZ".to_string()]);
                    offered_q = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            offered_q,
            "the [Quartzmon] alternative was offered with 4+ undercards"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-QZ")),
            "Astamon digivolved into [Quartzmon]"
        );
    }

    /// §2-3-5-2: "reduce the digivolution cost by 3" reduces what must be PAID, so it is subject to
    /// the opponent's "your opponent can't reduce digivolution costs" lock — exactly like the
    /// under-Tamer branch of the same sentence. A price the card computes for itself escapes it.
    #[test]
    fn a_reduction_lock_denies_the_hand_branchs_minus_three() {
        // The opponent's declarative reduction lock (BT5-008/021 family), live on OUR turn.
        static REDUCTION_LOCK: CardDef = CardDef {
            number: "T-RLOCK",
            name: "Lockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::OpponentTurn,
                lock: RuleLock::OpponentDigivolveCostReduction,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &QUARTZMON, &PL4, &SRC_LV3, &REDUCTION_LOCK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-S3", "T-S3", "T-S3", "T-PL4"]));
        g.players[0].hand = vec!["BT12-081".into(), "T-QZ".into()];
        g.players[0].deck = vec!["T-S3".into(); 4];
        g.players[1].battle.push(inst(2, &["T-RLOCK"])); // the lock is live on p0's turn
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-QZ")),
            "Astamon digivolved into [Quartzmon]"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            3 + 5,
            "Astamon's own line (3) plus [Quartzmon]'s FULL printed line (5) — the -3 is locked out"
        );
    }

    // effect[1] inherited [When Attacking][OPT]: the carrier "has ＜Save＞ in its text" (the buried
    // Astamon sits under a ＜Save＞-printing top) → ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_carrier_has_save_text() {
        let reg = Registry::new(vec![&CARD, &SAVE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Astamon buried under a ＜Save＞-printing top (ActiveAt::Inherited needs it NOT be its own top).
        g.players[0].battle.push(inst(1, &["BT12-081", "T-SAVE3"]));
        g.players[0].deck = vec!["DRAWME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "DRAWME"),
            "carrier has ＜Save＞ in its text → drew"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-081".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let before = g.players[0].hand.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            c.players[0].hand.len() > before
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
