//! EX4-028 Doumon（ドウモン） — Digimon / Yellow·Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Wizard]. Digivolve: Yellow/Blue 4 from Lv.4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from [Kyubimon]
//!   The name of this card/Digimon is also treated as [Taomon].
//!   [On Play] [When Digivolving] Return 1 of your opponent's Digimon with 6000 DP or less to its
//!     owner's hand.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3472 — the "(Rule) Name: Also treated as [Taomon]" always treats this card as ALSO having
//!   the [Taomon] name. Q3471/Q5495–5498 (option-use) mirror EX4-024/026's inherited box.
//!
//! - `also_named: &["タオモン"]` (§A7 name alias — a NAME source; the special "3 from [Kyubimon]"
//!   line is alias-aware, so it accepts EX4-026 Youkomon, which is also treated as [Kyubimon]).
//! - digivolve: printed Yellow/Blue Lv.4 line = TWO single-colour OR lines. Plus the special
//!   "3 from [Kyubimon]" → a bare-name exact line cost 3.
//! - effects[0]/[1] `[On Play]` / `[When Digivolving]` (one box, two timings → two effects, same
//!   `run`): return 1 opponent Digimon with ≤6000 DP to its owner's hand (mandatory when a target
//!   exists).
//! - inherited `[Your Turn][Once Per Turn]` = `When::WhenOptionUsed`: an original-use-cost ≥ 2 Option
//!   → 1 opponent Digimon gets -2000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_028::BOUNCE_PICK;
use crate::decision::prompt::catalog::ex4_028::DEBUFF_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(6000), false, &BOUNCE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Your Turn][Once Per Turn]`: an original-use-cost ≥ 2 Option → 1 opponent -2000 DP.
fn inherited_option_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    if facts.use_cost().absent_or(|c| c < 2) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-028",
    name: "ドウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    also_named: &["タオモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("キュウビモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Return 1 of your opponent's Digimon with 6000 DP or less to its owner's hand.",
                "【登場時】【進化時】DP6000以下の相手のデジモン1体を相手の手札に戻す。",
                "【登場時】【進化時】將對方1隻DP值6000以下的數碼寶貝放回對方的手牌。",
                "【登场时】【进化时】将对方1只DP不高于6000的数码宝贝放回到其手牌中。",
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
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Kyubimon-aliased Lv.4 source (mirrors EX4-026 Youkomon being also treated as [Kyubimon]).
    static KYUBI: CardDef = CardDef {
        number: "T-KYU",
        name: "ヨウコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        also_named: &["キュウビモン"],
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A cost-2 Option (the inherited box's trigger) and a Lv.6 body to wear the buried Doumon.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigoption",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0): the same bounce, reached by paying the printed play cost.
    #[test]
    fn on_play_bounces_le_6000_opponent() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPP6, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-028".into()];
        g.players[1].battle.push(inst(10, &["T-OPP6"])); // 6000 — bounceable
        g.players[1].battle.push(inst(11, &["T-OPP7"])); // 9000 — not
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 DP opponent left the battle area"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-OPP6".to_string()],
            "…back to its owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 one stayed"
        );
        assert_eq!(c.memory, 9 - 7, "the printed play cost was paid");
    }

    // Inherited [Your Turn][OPT] (effect index 2): using a cost-≥2 Option debuffs an opponent by
    // -2000 DP for the turn.
    #[test]
    fn inherited_cost2_option_use_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPP6, &OPP7, &OPT2, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-028", "T-TOP6"])); // the carrier wearing the box
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"])); // 9000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            9000 - 2000,
            "the opponent Digimon took -2000 DP for the turn"
        );
        assert_eq!(c.memory, 6 - 2, "the Option's use cost was paid");
    }

    #[test]
    fn also_named_taomon() {
        assert!(
            crate::test_name_is(&CARD, "タオモン"),
            "the (Rule) name alias applies"
        );
        assert!(
            crate::test_name_is(&CARD, "ドウモン"),
            "keeps its printed name"
        );
    }

    // Special digivolution from a [Kyubimon]-aliased source (Youkomon) for cost 3, bouncing a ≤6000.
    #[test]
    fn digivolve_from_kyubimon_alias_and_bounce() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPP6, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KYU"]));
        g.players[0].hand = vec!["EX4-028".into()];
        g.players[0].deck = vec!["T-KYU".into()];
        g.players[1].battle.push(inst(2, &["T-OPP6"])); // 6000 (bounce target)
        g.players[1].battle.push(inst(3, &["T-OPP7"])); // 9000 (not a target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 5, "the [Kyubimon] special line cost 3 (8 − 3)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤6000 opponent was bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the 9000 one is untouched"
        );
    }
}
