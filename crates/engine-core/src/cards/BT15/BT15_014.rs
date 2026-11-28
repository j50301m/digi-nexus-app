//! BT15-014 Garudamon ACE（ガルダモンACE） — Digimon / Red / Lv.5 / DP 7000 / play 4 / digivolve Red 3 from Lv.4 /
//!   Ultimate / Vaccine / [Birdkin].
//! Effect: {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!           paying the cost.)
//!         [On Play][When Digivolving] You may play 1 play cost 4 or lower red Tamer card from your
//!           hand without paying the cost.
//!         [All Turns][Once Per Turn] When one of your Tamers is played, delete 1 of your opponent's
//!           Digimon with ＜Blocker＞.
//! Special Rule: ＜Overflow (-3)＞ (As this card moves from the battle area or under a card to another
//!           area, lose 3 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, ST20-11/BT14-014 template): pick one
//!   controller Digimon meeting a printed digivolve line (COST waived only) and digivolve it into this
//!   card free.
//!
//! - effect[1]/[2] `[On Play]`+`[When Digivolving]` (same run): an optional "you may play 1 red Tamer
//!   with play cost ≤4 from hand free" (labeled yes/no gate, then a labeled pick; no candidate ⇒ skip).
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_014::DELETE_BLOCKER_PICK;
use crate::decision::prompt::catalog::bt15_014::PLAY_TAMER_GATE;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT15-014");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand counter
    // declines the counter itself (single-counter collapse, ST20-11/BT14-014).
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

/// "a red Tamer card with a play cost of 4 or lower" in hand.
fn red_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Red)
        && d.is_play_cost_at_most(4)
}

fn play_red_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], red_tamer_le4, &PLAY_TAMER_GATE)
}

fn on_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "when one of YOUR Tamers is played"
        }
        true
    })
}

fn on_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().has_keyword(Property::Blocker),
            false,
            &DELETE_BLOCKER_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-014",
    name: "ガルダモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRDKIN],
    also_named: &["ガルダモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 play cost 4 or lower red Tamer card from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、登場コスト4以下の赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中，1張登場消耗值4以下紅色的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的红色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your Tamers is played, delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【お互いのターン】［ターンに1回］自分のテイマーが登場したとき、≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方馴獸師登場時，消滅對方1隻持有《格擋》的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的驯兽师登场时，消灭对方1只拥有《阻挡者》效果的数码宝贝。",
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
                run: |ctx| play_red_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_red_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_tamer_played_trigger)),
                run: |ctx| on_tamer_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red source (satisfies the printed Red Lv.4 line).
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER_OPP: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN_OPP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_ace_name_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-014"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "ガルダモン"));
        assert!(crate::test_name_is(&CARD, "ガルダモンACE"));
    }

    // [When Digivolving]: digivolve onto a Lv.4 red → play a red Tamer ≤4 free → its play fires the
    // [All Turns] delete-Blocker box (delete the opponent ＜Blocker＞; the plain opp survives).
    #[test]
    fn digivolve_plays_tamer_then_deletes_blocker() {
        let reg = Registry::new(vec![&CARD, &RED4, &RED_TAMER, &BLOCKER_OPP, &PLAIN_OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R4"], false));
        g.players[0].hand = vec!["BT15-014".into(), "T-RTMR".into()];
        g.players[0].deck = vec!["T-R4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // ＜Blocker＞ opp
        g.players[1].battle.push(inst(11, &["T-PLN"], false)); // plain opp
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free Tamer play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the red Tamer
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&DELETE_BLOCKER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RTMR")),
            "the red Tamer was played free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ＜Blocker＞ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the plain opponent survives"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, blast-digivolve a Lv.4 red into
    // Garudamon ACE for cost 0 from hand.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        let reg = Registry::new(vec![&CARD, &RED4]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks p1
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R4"], false)); // p0 attacker
        g.players[1].battle.push(inst(2, &["T-R4"], true)); // p1 Lv.4 red (suspended, attackable)
        g.players[1].hand = vec!["BT15-014".into()];
        g.players[1].deck = vec!["T-R4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // the single hand counter → blast source
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the optional Tamer play
        }
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-R4", "BT15-014"],
            "blast-digivolved into Garudamon ACE"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "BT15-014"),
            "left the hand"
        );
    }

    // [On Play]: play a red Tamer ≤4 free → its play fires the [All Turns] delete-Blocker box.
    #[test]
    fn on_play_plays_tamer_then_deletes_blocker() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &BLOCKER_OPP, &PLAIN_OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-014".into(), "T-RTMR".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // ＜Blocker＞ opp
        g.players[1].battle.push(inst(11, &["T-PLN"], false)); // plain opp
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&DELETE_BLOCKER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RTMR")),
            "the red Tamer was played free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ＜Blocker＞ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the plain opponent survives"
        );
    }

    // §4-19 ＜Overflow (-3)＞: leaving the field costs the controller 3 memory.
    #[test]
    fn overflow_loses_3_memory_on_leave() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut mg = inst(1, &["BT15-014"], false);
        mg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-7000),
            crate::DurationData::ThisTurn, // 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(mg);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Garudamon ACE left (0 DP)"
        );
        assert_eq!(c.memory, 2, "Overflow(-3): lost 3 memory (5 → 2)");
    }
}
