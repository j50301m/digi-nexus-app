//! EX2-021 Kyubimon（キュウビモン） — Yellow Digimon, Lv.4, DP 5000, play cost 6, Champion, [Mysterious Beast], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect:
//!   [When Digivolving] Reveal the top 3 cards of your deck. Add 1 Option card with [Plug-In] in
//!             its name among them to your hand. Place the remaining cards at the bottom of your
//!             deck in any order.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more,
//!            1 of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//! (ja) 【進化時】自分のデッキの上から3枚オープンする。その中の名称に「プラグイン」を含むオプション
//!      カード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。
//! Q&A: Q3306, Q3308, Q3309.

use crate::card_query::catalog::ex2_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_021::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex2_021::REVEAL_PROMPT;

fn plug_in_option(r: &RevealedCard) -> bool {
    r.is_option_card() && r.matches_option_name(&query::PRINTED_1)
}

fn when_digivolving_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, plug_in_option, &REVEAL_PROMPT)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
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
    number: "EX2-021",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    effect_texts: &[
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
                "[When Digivolving] Reveal the top 3 cards of your deck. Add 1 Option card with [Plug-In] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の名称に「プラグイン」を含むオプションカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【進化時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「外掛程式」的行動卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“插件”的选项卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| when_digivolving_reveal(ctx),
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
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [When Digivolving]: reveal 3, add the [Plug-In] Option, the filler to deck bottom.
    #[test]
    fn when_digivolving_adds_plugin() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["T-REN"])); // Renamon to digivolve
        g.players[0].hand = vec!["EX2-021".into()];
        // top = tail: revealed top 3 = PLUG(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-PLUG".into()];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLUG".to_string()),
            "Plug-In Option added to hand"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // Inherited [Your Turn][OPT]: using a cost-2 Option debuffs 1 opponent Digimon by 2000.
    #[test]
    fn inherited_debuffs_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN, &FOE]);
        let mut g = base();
        // Kyubimon buried under a Renamon → inherited box live (the top must be a live source).
        g.players[0].battle.push(on_field(1, &["EX2-021", "T-REN"]));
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
