//! EX4-026 Youkomon（ヨウコモン） — Digimon / Yellow·Blue / Lv.4 / DP 5000 / play cost 4 / Champion / Data /
//!   [Mysterious Beast]. Digivolve: Yellow/Blue 3 from Lv.3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from [Renamon]
//!   The name of this card/Digimon is also treated as [Kyubimon].
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon gains
//!     ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!     opponent to attack it instead.)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3468 — the "(Rule) Name: Also treated as [Kyubimon]" always treats this card as ALSO having
//!   the [Kyubimon] name. Q3466/Q5491–5494 (option-use) mirror EX2-019/EX4-024's inherited box: the
//!   current use cost at declaration is read; a non-"use" activation ([Security]/＜Delay＞) doesn't trigger.
//!
//! - `also_named: &["キュウビモン"]` (§A7 name alias — the (Rule) name; it is a NAME source, so
//!   "w/[Kyubimon] in name" references / bare `[Kyubimon]` reads see this card).
//! - digivolve: printed Yellow/Blue Lv.3 line = TWO single-colour OR lines. Plus the special
//!   "2 from [Renamon]" → a bare-name exact line cost 2.
//! - effects[0]/[1] `[On Play]` / `[When Digivolving]` (one box, two timings → two effects, same
//!   `run`): 1 of your Digimon gains ＜Blocker＞ until the opponent's turn ends (mandatory — Youkomon
//!   is always a legal target).
//! - inherited `[Your Turn][Once Per Turn]` = `When::WhenOptionUsed`: you use an Option with an
//!   original use cost ≥ 2 → 1 opponent Digimon gets -2000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_026::BLOCKER_PICK;
use crate::decision::prompt::catalog::ex4_026::DEBUFF_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Your Turn][Once Per Turn]`: you use an Option with an original use cost ≥ 2 → 1
/// opponent Digimon gets -2000 DP for the turn.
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
    number: "EX4-026",
    name: "ヨウコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    also_named: &["キュウビモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("レナモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【登場時】【進化時】次の相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンをレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【登場時】【進化時】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，使此數碼寶貝休息，並將攻擊對象變為此數碼寶貝）。",
                "【登场时】【进化时】直到下个对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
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

    static RENAMON: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // (Rule) name: Youkomon is also treated as [Kyubimon].
    // [On Play] (effect index 0): the same ＜Blocker＞ grant, reached by paying the printed play cost.
    #[test]
    fn on_play_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &OPP, &OPT2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-REN"])); // a second candidate → the pick is real
        g.players[0].hand = vec!["EX4-026".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the chosen Digimon gained ＜Blocker＞"
        );
        assert_eq!(c.memory, 6 - 4, "the printed play cost was paid");
    }

    #[test]
    fn also_named_kyubimon() {
        assert!(
            crate::test_name_is(&CARD, "キュウビモン"),
            "the (Rule) name alias applies"
        );
        assert!(
            crate::test_name_is(&CARD, "ヨウコモン"),
            "still keeps its printed name"
        );
    }

    // [When Digivolving] (from [Renamon] for cost 2): 1 of your Digimon gains ＜Blocker＞.
    #[test]
    fn digivolve_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &RENAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-REN"]));
        g.players[0].hand = vec!["EX4-026".into()];
        g.players[0].deck = vec!["T-REN".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // grant to self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(e.committed().memory, 3, "the [Renamon] special line cost 2");
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
            "Youkomon gained ＜Blocker＞"
        );
    }

    // Inherited [Your Turn][OPT]: using a cost-2 Option debuffs an opponent Digimon by -2000 DP.
    #[test]
    fn inherited_debuffs_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &OPP, &OPT2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-026", "T-REN"])); // Youkomon buried → inherited live
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"])); // 5000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            3000,
            "the opponent Digimon lost 2000 DP (5000 → 3000)"
        );
    }
}
