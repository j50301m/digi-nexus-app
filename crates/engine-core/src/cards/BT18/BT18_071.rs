//! BT18-071 ShadowSeraphimon ACE（ブラックセラフィモンACE） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play cost 7 / Mega /
//!   Virus / [Seraph]. (Rule) Trait: Has [Three Great Angels].
//! Digivolve: Black·Yellow Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Seraphimon]: Cost 1/[Sephirothmon] w/[Mercurymon]
//!           in digivolution cards: Cost 4
//!         [Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!           paying the cost.)
//!         ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!           opponent to attack it instead.)
//!         [On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon.
//!         [All Turns] [Once Per Turn] When attack targets change, 1 of your opponent's Digimon gets
//!           -5000 DP for the turn.
//! Special Rule: ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!           than those, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (the BT17-077 ACE template): blast-digivolve a legal
//!   source into THIS card for cost 0.
//!
//! References: §2-3-1-4, §4-19, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_071::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt18_071::DEDIGIV_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT18-071");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 3 }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_target_switched(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -5000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-071",
    name: "ブラックセラフィモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Black·Yellow Lv.5 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Seraphimon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("セラフィモン"),
            ..DigivolveReq::EMPTY
        },
        // [Sephirothmon] w/[Mercurymon] in digivolution cards: Cost 4 (name_exact + under_name).
        DigivolveReq {
            cost: 4,
            name_exact: Some("セフィロトモン"),
            under_name: Some("メルキューレモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SERAPH],
    rule_traits: &["三大天使"],
    also_named: &["ブラックセラフィモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Blocker,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化3≫。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化3》。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化3》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, 1 of your opponent's Digimon gets -5000 DP for the turn.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、ターン終了まで、相手のデジモン1体をDP-5000。",
                "【雙方回合】［每回合1次］攻擊對象變更時，在回合結束前，對方1隻數碼寶貝的DP值-5000。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，直到回合结束为止，对方1只数码宝贝的DP-5000。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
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
        // Printed "X/Y" digivolve = OR (§4-24): every printed COLOUR line is single-colour.
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
    }

    #[test]
    fn icons_alias_and_rule_trait() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ブラックセラフィモン"));
        assert!(crate::test_name_is(&CARD, "ブラックセラフィモンACE"));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "三大天使"));
    }

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "セラフィモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // §16-12: ＜De-Digivolve＞ stops once the TOP card is Lv.3-or-lower, so the cards ABOVE the Lv.3
    // base must each be > Lv.3 for all three to be trashable.
    static OPP_MID4: CardDef = CardDef {
        number: "T-OM4",
        name: "OppMid4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_MID5: CardDef = CardDef {
        number: "T-OM5",
        name: "OppMid5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.5 source blast-digivolves into the ACE for free.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // a Lv.5 black source (legal blast source)
        g.players[0].hand = vec!["BT18-071".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    let selected = labels
                        .iter()
                        .position(|label| label.en.contains("Black"))
                        .expect("the original printed condition is offered");
                    e.answer_choice(Answer::Number(selected as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [When Digivolving] ＜De-Digivolve 3＞ MANDATORY target (the opponent's iid 10).
                DecisionKind::ChooseDigimon { options, min, .. } if min >= 1 => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-071"),
            "blast-digivolved into the ACE"
        );
    }

    // effect[1] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_dedigivolves_three() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID4, &OPP_MID5, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-071".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-OB", "T-OM4", "T-OM5", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "the opponent was ＜De-Digivolve 3＞'d to its Lv.3 base by [On Play]"
        );
    }

    // [When Digivolving] ＜De-Digivolve 3＞ 1 opponent Digimon (peels its top 3).
    #[test]
    fn digivolving_dedigivolves_three() {
        let reg = Registry::new(vec![
            &CARD, &LV5, &OPP_BASE, &OPP_MID4, &OPP_MID5, &OPP_TOP, &JUNK,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // Lv.5 source
        g.players[0].hand = vec!["BT18-071".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
        // opponent Lv.6 over an ascending Lv.3/4/5 stack (4 cards) → De-Digivolve 3 peels the Lv.6/5/4
        // tops (all > Lv.3, §16-12) and stops at the Lv.3 base → 1 card left.
        g.players[1]
            .battle
            .push(inst(20, &["T-OB", "T-OM4", "T-OM5", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    // the digivolve cost choice (Black Lv.5 line cost 4) — pick the cheapest available.
                    let pick = labels.iter().position(|l| l.en.contains('4')).unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "the opponent was ＜De-Digivolve 3＞'d to its Lv.3 base"
        );
    }
}
