//! BT13-012 GeoGreymon（ジオグレイモン） — digimon / red·yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Dinosaur].
//! Digivolve: colors red·yellow; cost 3; level 3.
//! Effect: [特殊進化] 〔進化〕『名称に「アグモン」を含み特徴に「恐竜型」を持つLv.3』から2
//! 【進化時】自分のセキュリティの内容を全て確認して、その中の赤か黄のテイマーカード1枚をコストを支払わずに登場できる。登場したなら、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。
//! Inherited: 【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、DP3000以下の相手のデジモン1体を消滅できる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_012::DELETE_GATE;
use crate::decision::prompt::catalog::bt13_012::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_012::PLAY_PICK;
use crate::decision::prompt::catalog::bt13_012::SEARCH_GATE;

/// "a red or yellow Tamer card" (the security-search filter).
fn red_or_yellow_tamer() -> CardFilter {
    CardFilter::any()
        .card_type(CardType::Tamer)
        .any_colors(&[Color::Red, Color::Yellow])
}

/// Q2270: the search is the effect's own mandatory private look at the whole stack; the play among
/// it is the "may". Q2271: ＜Recovery＞ only if a card was really played; the shuffle happens either way.
fn when_digivolving_search_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(index) = ctx.for_play(
                ctx.controller,
                CardZone::Security,
                ctx.pick_inspected_security_card_gated(
                    batch.clone(),
                    red_or_yellow_tamer(),
                    &SEARCH_GATE,
                    &PLAY_PICK,
                ),
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayInspectedSecurity {
                    batch: batch.clone(),
                    index,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |_, applied| {
                    let mut ops = Vec::new();
                    if !applied.played().is_empty() {
                        ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
                    }
                    ops.push(Op::FinishSecurityInspection { batch });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        },
    ))
}

fn inherited_on_tamer_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-012",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 2 from Lv.3 w/[Agumon] in name and [Dinosaur] trait.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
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
                "[When Digivolving] Search your security stack, and you may play 1 red or yellow Tamer card among it without paying the cost. If you did, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, shuffle your security stack.",
                "【進化時】自分のセキュリティの内容を全て確認して、その中の赤か黄のテイマーカード1枚をコストを支払わずに登場できる。登場したなら、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。",
                "【進化時】確認我方安全區卡片全部的內容後，其中1張紅色或黃色馴獸師卡不需耗費消耗值即可登場。若登場後，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，將我方的安全區卡片洗牌。",
                "【进化时】确认我方所有的安防卡牌内容，可以不支付费用登场其中的1张红色或黄色驯兽师卡牌。若选择登场，则《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, you may delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、DP3000以下の相手のデジモン1体を消滅できる。",
                "【我方回合】［每回合1次］我方紅色或黃色馴獸師休息時，可以消滅對方1隻DP值3000以下的數碼寶貝。",
                "【我方的回合】[每回合1次]当我方的红色或黄色驯兽师转换为休息状态时，可以消灭对方1只DP不高于3000的数码宝贝。",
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
                run: |ctx| when_digivolving_search_security(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_tamer_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON_DINO: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: special-digivolve from [Agumon] w/[Dinosaur] (cost 2), search security,
    // play the red/yellow Tamer free, ＜Recovery+1＞, shuffle.
    #[test]
    fn special_digivolve_searches_security_plays_tamer_and_recovers() {
        let reg = Registry::new(vec![&CARD, &AGUMON_DINO, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // the [Agumon]/[Dinosaur] line costs 2
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // an Agumon (Dinosaur) Lv.3 source
        g.players[0].hand = vec!["BT13-012".into()];
        g.players[0].security = vec!["T-RT".into()]; // a red/yellow Tamer in security
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw + Recovery
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // AGUMON_DINO (Red Lv.3) now satisfies both the split Red colour line
                // (cost 3) and the special [Agumon]/[Dinosaur] line (cost 2) — pick the cheaper
                // (index 0 of the sorted-distinct costs [2, 3]) to keep this test's cost-2 assertion.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 2, "special [Agumon]/[Dinosaur] line cost 2");
        // The Tamer was played from security; ＜Recovery+1＞ refilled the stack to its prior size.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT")),
            "the red/yellow Tamer was played from security"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "played 1 out of security (-1) then ＜Recovery+1＞ (+1) = net unchanged"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_search_offers_only_red_or_yellow_tamers() {
        let reg = Registry::new(vec![&CARD, &AGUMON_DINO, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // the [Agumon]/[Dinosaur] line costs 2
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // an Agumon (Dinosaur) Lv.3 source
        g.players[0].hand = vec!["BT13-012".into()];
        g.players[0].security = vec!["T-RT".into()]; // a red/yellow Tamer in security
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw + Recovery
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Mode(2)", "YesNo", "Cards[\"T-RT\"] 1..1"]);
    }

    // Q2271: with no playable Tamer in security, ＜Recovery＞ does NOT occur (still shuffles).
    #[test]
    fn no_playable_tamer_no_recovery() {
        let reg = Registry::new(vec![&CARD, &AGUMON_DINO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT13-012".into()];
        g.players[0].security = vec!["T-FILL".into()]; // not a Tamer → nothing to play
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // AGUMON_DINO (Red Lv.3) now satisfies both the split Red colour line (cost 3)
        // and the special [Agumon]/[Dinosaur] line (cost 2) — the FIRST decision is the cost
        // `ChooseMode` (index 0 of [2, 3]); no yes/no gate follows (no playable Tamer candidate).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut looked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("nothing to play: no play question")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => {
                    // Q2270: the whole stack is still looked at.
                    looked = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            looked,
            "the security stack was searched even with nothing to play"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no ＜Recovery＞ (no Tamer was played)"
        );
    }

    // Inherited [Your Turn][Once Per Turn] (box #1, `When::WhenSuspended`): a red Tamer
    // suspending as its own [Main] cost fires the shared handler — delete the ≤3000-DP opponent.
    #[test]
    fn inherited_deletes_le3000_when_a_red_tamer_suspends() {
        static SELF_SUSPEND_TAMER: CardDef = CardDef {
            number: "T-SST",
            name: "T-SST",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: me,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static SMALL_OPP: CardDef = CardDef {
            number: "T-SOP",
            name: "T-SOP",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static TOP12: CardDef = CardDef {
            number: "T-TOP12",
            name: "T-TOP12",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP12, &SELF_SUSPEND_TAMER, &SMALL_OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Inherited (`ActiveAt::Inherited`): BT13-012 must be BURIED under a top card.
        g.players[0].battle.push(inst(1, &["BT13-012", "T-TOP12"]));
        g.players[0].battle.push(inst(2, &["T-SST"]));
        g.players[1].battle.push(inst(20, &["T-SOP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![20]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤3000-DP opponent was deleted"
        );
    }
}
