//! EX2-023 Taomon（タオモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Wizard], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect:
//!   [When Digivolving] You may play 1 [Rika Nonaka] from your hand without paying its memory cost.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more,
//!            1 of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//! (ja) 【進化時】自分の手札から、「牧野留姫」1枚をコストを支払わずに登場できる。
//!
//! - box0 `[When Digivolving]`: "you may play 1 [Rika Nonaka] from hand without paying its memory
//!   cost" → `play_one_card_from_zones_gated` over `Zone::Hand` (labeled yes/no gate, then the
//!   mandatory pick). Empty candidate set ⇒ silently skipped.
//! - inherited box `[Your Turn][Once Per Turn]` = `When::WhenOptionUsed` (N4 broadcast) +
//!   `ActiveAt::Inherited`: gated `[Your Turn]` + "you use" + the used Option's current use cost at declaration
//!   ≥ 2 (Q3308/Q3309) → a MANDATORY pick of 1 opponent Digimon → `Op::ModifyDp { -2000, ThisTurn }`.
//!   A `[Security]` resolution / ＜Delay＞ activation is not a "use" (Q3315).

use crate::card_query::catalog::ex2_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_023::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex2_023::PLAY_RIKA_GATE;

fn is_rika(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn when_digivolving_play_rika(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_rika, &PLAY_RIKA_GATE)
}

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
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-023",
    name: "タオモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [Rika Nonaka] from your hand without paying its memory cost.",
                "【進化時】自分の手札から、「牧野留姫」1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張「牧野留姬」不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张“牧野留姬”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】［ターンに1回］自分が使用コスト2以上のオプションカードを使用したとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，本回合中，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| when_digivolving_play_rika(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "Amethyst Plug-In α",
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [When Digivolving]: opt in → play the Rika Nonaka from hand for free.
    #[test]
    fn when_digivolving_plays_rika_free() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &RIKA]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["T-REN"]));
        g.players[0].hand = vec!["EX2-023".into(), "T-RIKA".into()];
        g.players[0].deck = vec!["T-REN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RIKA")),
            "Rika Nonaka was played to the field for free"
        );
    }

    // Inherited [Your Turn][OPT]: using a cost-2 Option debuffs 1 opponent Digimon by 2000.
    #[test]
    fn inherited_debuffs_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN, &FOE]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["EX2-023", "T-REN"]));
        g.players[0].hand = vec!["T-PLUG".into()];
        g.players[1].battle.push(on_field(2, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
            "5000 − 2000 debuff"
        );
    }
}
