//! BT17-032 Kyubimon（キュウビモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / digivolve Yellow 2 from Lv.3
//!   / Champion / Data / [Mysterious Beast].
//! Effect: [When Digivolving] If you don't have [Rika Nonaka], you may play 1 [Rika Nonaka] from
//!   your hand without paying the cost.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1
//!   of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.
//! Security: (none)
//! Q&A (shared family BT17-031/038): Q2782/Q2783 — the "when you use an Option" trigger fires after
//!   the used Option's [Main], only on an actual USE; Q5455/Q5456 — the ≥2 check reads the ORIGINAL
//!   use cost (a reduced/free use still triggers).
//!
//! - effect[0] `[When Digivolving]`: a single optional "you may play 1 …" — GATED on "If you don't
//!   have [Rika Nonaka]" (no [Rika Nonaka] Tamer in YOUR play, §4-10 in-play), then a labeled yes/no
//!   gate, then the mandatory labeled pick (ST17-09 order); empty candidates ⇒ skipped. Plays the
//!   chosen [Rika Nonaka] from hand for free (`Op::PlayCardFromZone{free:true}`).
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): the BT17-031 shared box
//!   (`inherited_option_used_seca`) — owned there, imported here (printed identically).

use crate::card_query::catalog::bt17_032 as query;
use crate::cards::card_bt17_031::inherited_option_used_seca;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_032::PLAY_RIKA_GATE;
use crate::decision::prompt::catalog::bt17_032::PLAY_RIKA_PICK;

/// "If you don't have [Rika Nonaka]" — no [Rika Nonaka] card in the controller's BATTLE area
/// (§4-10: "have … in play"). A Tamer-or-Digimon top NAMED [Rika Nonaka] (§2-3-1-2).
fn controls_rika(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

// [When Digivolving]: if you don't have [Rika Nonaka], you may play 1 [Rika Nonaka] from hand free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if controls_rika(ctx) {
        return Ok(Outcome::Nothing); // "If you don't have [Rika Nonaka]"
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_RIKA_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_RIKA_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-032",
    name: "キュウビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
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
                "[When Digivolving] If you don't have [Rika Nonaka], you may play 1 [Rika Nonaka] from your hand without paying the cost.",
                "【進化時】自分の「牧野留姫」がいないなら、自分の手札から、「牧野留姫」1枚をコストを支払わずに登場できる。",
                "【進化時】若場上不存在我方「牧野留姬」，從我方手牌中，1張「牧野留姬」不需耗費消耗值即可登場。",
                "【进化时】若我方的场上不存在“牧野留姫”，则可以从我方的手牌中，不支付费用登场1张“牧野留姫”。",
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
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_seca(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RENA: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with no [Rika] in play: yes → play [Rika Nonaka] from hand for free.
    #[test]
    fn plays_rika_free_when_none_in_play() {
        let reg = Registry::new(vec![&CARD, &RENA, &RIKA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-REN"])); // Lv.3 digivolve source
        g.players[0].hand = vec!["BT17-032".into(), "T-RIKA".into()];
        g.players[0].deck = vec!["T-REN".into(); 2]; // §8-1-3 draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RIKA")),
            "Rika played for free"
        );
        assert_eq!(
            c.memory,
            5 - 2,
            "only the digivolve cost 2 was paid; the Rika play was free"
        );
    }

    // [When Digivolving] with a [Rika] already in play: the gate is never offered.
    #[test]
    fn no_offer_when_rika_already_in_play() {
        let reg = Registry::new(vec![&CARD, &RENA, &RIKA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-REN"]));
        g.players[0].battle.push(inst(2, &["T-RIKA"])); // a Rika already in play
        g.players[0].hand = vec!["BT17-032".into(), "T-RIKA".into()];
        g.players[0].deck = vec!["T-REN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // No "If you don't have Rika" → no gate, the digivolve resolves directly.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RIKA"),
            "the hand Rika stayed (the play was never offered)"
        );
    }

    // box1 inherited [Your Turn][OPT] (`When::WhenOptionUsed`, shared with BT17-031): using a cost-2
    // Option grants 1 opponent Digimon ＜Security A. -1＞.
    #[test]
    fn inherited_seca_minus_on_cost2_option() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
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
        static OPT2: CardDef = CardDef {
            number: "T-OPT2",
            name: "Bigopt",
            card_type: CardType::Option,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &OPT2, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // Kyubimon buried under a Yellow top so its inherited box is live (and §4-22 colours the Option).
        g.players[0].battle.push(inst(1, &["BT17-032", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[0].deck = vec!["T-TOP".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![9])],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp Digimon gained ＜Security A. -1＞"
        );
    }
}
