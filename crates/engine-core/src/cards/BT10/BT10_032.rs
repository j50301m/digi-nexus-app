//! BT10-032 Renamon（レナモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Beastkin].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 Option card with [Plug-In] in its name
//!         and 1 yellow Tamer card among them to your hand. Place the rest at the bottom of your deck
//!         in any order.
//! Inherited: [Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of
//!            your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - `[On Play]`: reveal 4, add 1 [Plug-In]-name Option AND 1 yellow Tamer (Q1953), rest to the deck
//!   BOTTOM (the owned reveal batch). Two grouped picks (each mandatory-as-possible, forced when one), the
//!   Tamer pick EXCLUDING the offset already taken for the Option (one physical card can't fill both).
//!
//! References: Q1955, Q1957, Q5450.

use crate::card_query::catalog::bt10_032 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_032::GROUP_PLUG_IN_OPTION;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_032::GROUP_YELLOW_TAMER;

use crate::decision::prompt::catalog::bt10_032::ADD_OPTION;
use crate::decision::prompt::catalog::bt10_032::ADD_TAMER;
use crate::decision::prompt::catalog::bt10_032::DEBUFF_PICK;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the Option add and the Tamer add are roles over the same reveal —
            // "one physical card can't fill both" is the window's unconditional cross-role exclusion.
            let opt_offsets = revealed_offsets_where(&revealed, |r| {
                r.is_option_card() && r.matches_option_name(&query::PRINTED_1)
            });
            let tamer_offsets = revealed_offsets_where(&revealed, |r| {
                r.card_type() == CardType::Tamer && r.has_color(Color::Yellow)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_OPTION.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PLUG_IN_OPTION.clone()),
                            eligible: opt_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TAMER.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_TAMER.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_option_used_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When YOU use an Option card with a cost of 2 or more".
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q1957/Q5450: read the used card's ORIGINAL/printed use cost, not the reduced pay amount.
    if !facts.use_cost().at_least(2) {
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
    number: "BT10-032",
    name: "レナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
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
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、このターンの間、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 Option card with [Plug-In] in its name and 1 yellow Tamer card among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「プラグイン」を含むオプションカードと黄のテイマー1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「外掛程式」的行動卡和黃色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“插件”的选项卡牌和1张黄色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLUGIN_OPT: CardDef = CardDef {
        number: "T-PLG",
        name: "プラグイン O",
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
    static CHEAP_OPT: CardDef = CardDef {
        number: "T-CHP",
        name: "Cheapo",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static Y_TAMER: CardDef = CardDef {
        number: "T-YTM",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Y3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 = Plug-In Option, yellow Tamer, 2 fillers → add both, rest to bottom.
    #[test]
    fn on_play_adds_plugin_option_and_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &PLUGIN_OPT, &Y_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-032".into()];
        // top→down: PLUGIN, Y_TAMER, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-YTM".into(),
            "T-PLG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLG"),
            "Plug-In Option added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YTM"),
            "yellow Tamer added"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the 2 fillers went to the deck bottom"
        );
    }

    // inherited: using a cost-2 Option on your turn → -2000 DP to a chosen opponent Digimon.
    #[test]
    fn inherited_debuffs_on_cost2_option_use() {
        let reg = Registry::new(vec![&CARD, &PLUGIN_OPT, &Y3, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // Renamon buried under a yellow Lv.3 (so the inherited box is live).
        g.players[0].battle.push(inst(1, &["BT10-032", "T-Y3"]));
        g.players[0].hand = vec!["T-PLG".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // OPP 5000 − 2000 = 3000.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "opponent got -2000 DP"
        );
    }

    // inherited: a cost-1 Option use does NOT trigger (printed cost < 2).
    #[test]
    fn inherited_no_debuff_below_cost2() {
        let reg = Registry::new(vec![&CARD, &CHEAP_OPT, &Y3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-032", "T-Y3"]));
        g.players[0].hand = vec!["T-CHP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "cost-1 Option → no trigger, no decision"
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "no debuff"
        );
    }
}
