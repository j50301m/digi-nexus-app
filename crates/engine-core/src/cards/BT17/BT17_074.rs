//! BT17-074 Eosmon（エオスモン） — Digimon / White / Lv.4 / DP 4000 / play 4 / Champion / Unknown / [Unknown].
//! Special Digivolution Condition: [Digivolve] [Morphomon]: Cost 2
//! Effect: [When Digivolving] If it's your turn, you may play 1 white Tamer card with a play cost of 4
//!           or less or 1 level 5 or lower [Eosmon] from your hand for a play cost of 2. If this
//!           effect played, your opponent may play 1 Tamer card from their hand without paying the cost.
//! Inherited: [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the
//!           target of attack to 1 of your [Eosmon].
//! Security: (none)
//! Q&A:
//!   Q2840 — the play "for a play cost of 2" charges 2 EVEN when the chosen card is a white Tamer with
//!     a play cost of 4 or less (the fixed cost 2 applies to both branches of the OR).
//!   Q2841 — the inherited switch may re-target an UNSUSPENDED [Eosmon] too (no suspended filter).

use crate::card_query::catalog::bt17_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_074::OPP_PLAY_GATE;
use crate::decision::prompt::catalog::bt17_074::PLAY_PICK;
use crate::decision::prompt::catalog::bt17_074::SWITCH_PROMPT;

/// "a white Tamer card with a play cost of 4 or less OR a level 5 or lower [Eosmon] card."
fn white_tamer_le4_or_lv5_eosmon(d: LiveCard<'_>) -> bool {
    let white_tamer = d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::White)
        && d.is_play_cost_at_most(4);
    let lv5_eosmon = d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && query::PRINTED_1.matches(&d);
    white_tamer || lv5_eosmon
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "If it's your turn" — the controller's turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Candidate hand cards (white Tamer ≤4 OR Lv≤5 Eosmon) as (index, card).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(white_tamer_le4_or_lv5_eosmon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            && let Some((index, _card)) = cands.get(pos)
        {
            // "for a play cost of 2" (Q2840): the effect NAMES the amount — 2 is charged even
            // for a white Tamer whose own play cost is 4. `Payment::Specified` says exactly
            // that. It used to be a synthesized discount
            // `printed.unwrap_or(2) - 2`, which defaulted a MISSING printed cost to the very
            // number it wanted to charge: the answer was right only because 2 == 2, and a
            // cost-less card would have silently been played for 0.
            ops.push(Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: *index,
                payment: Payment::Specified(2),
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        if applied.played().is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opp = 1 - ctx.controller;
        let chosen = ctx.for_play(
            opp,
            CardZone::Hand,
            ctx.pick_zone_cards_for_prompt(
                opp,
                opp,
                CardZone::Hand,
                CardFilter::any().card_type(CardType::Tamer),
                0,
                1,
                &OPP_PLAY_GATE,
            ),
        )?;
        Ok(ops_or_nothing(
            chosen
                .first()
                .map(|&index| Op::PlayCardFromZone {
                    player: opp,
                    zone: Zone::Hand,
                    index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                })
                .into_iter()
                .collect(),
        ))
    }))
}

/// Inherited `[Opponent's Turn][OPT]`: switch the attack onto 1 of your [Eosmon].
fn inherited_switch(ctx: &Ctx) -> RunResult {
    // "[Opponent's Turn]" — only on the opponent's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "1 of YOUR [Eosmon]" — the controller's [Eosmon] (Q2841: unsuspended too — no suspended filter).
    let opts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon().matches_name(&query::PRINTED_1));
    if opts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "you may" — the controller (defender) chooses, optional.
    let chosen = ctx.pick_from_iids_prompt(opts, 0, 1, &SWITCH_PROMPT)?;
    match chosen.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid.clone()),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-074",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    // [Special Digivolution Condition] [Digivolve] [Morphomon]: Cost 2 (no printed colour line).
    digivolve: &[DigivolveReq {
        name_exact: Some("モルフォモン"),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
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
                "[When Digivolving] If it's your turn, you may play 1 white Tamer card with a play cost of 4 or less or 1 level 5 or lower [Eosmon] from your hand for a play cost of 2. If this effect played, your opponent may play 1 Tamer card from their hand without paying the cost.",
                "【進化時】自分のターンなら、自分の手札から、白の登場コスト4以下のテイマーカードかLv.5以下の「エオスモン」1枚を登場コスト2で登場できる。この効果で登場したなら、相手は相手の手札から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】若是我方回合，從我方手牌中，1張白色登場消耗值4以下的馴獸師卡或Lv.5以下的「厄俄斯獸」耗費登場消耗值2即可登場。若以此效果登場，對方從對方手牌中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】若在我方的回合中，则可以从我方的手牌中，以登场费用2登场1张登场费用不高于4的白色驯兽师卡牌或1张等级不高于Lv.5的“厄俄斯兽”。若通过此效果登场，则对方可以从其手牌中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the target of attack to 1 of your [Eosmon].",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を自分の「エオスモン」1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變為我方1隻「厄俄斯獸」。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方的1只“厄俄斯兽”。",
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
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_switch(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MORPHOMON: CardDef = CardDef {
        number: "T-MOR",
        name: "モルフォモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE_TAMER: CardDef = CardDef {
        number: "T-WT",
        name: "Whitemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Oppmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("モルフォモン") && r.cost == 2)
        );
    }

    // [When Digivolving] (your turn): play a white Tamer for a cost of 2 (Q2840), then opponent plays.
    #[test]
    fn when_digivolving_plays_tamer_for_cost2_then_opponent() {
        let reg = Registry::new(vec![&CARD, &MORPHOMON, &WHITE_TAMER, &OPP_TAMER, &FILLER]);
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-MOR"])); // a Morphomon to digivolve
        g.players[0].hand = vec!["BT17-074".into(), "T-WT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-OT".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_opp = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.chooser == 1 {
                saw_opp = true;
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-WT"))
                );
                assert_eq!(
                    e.game().memory,
                    4,
                    "Digi 2 and actual Play 2 precede the opponent question"
                );
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(saw_opp, "the opponent was offered a Tamer play");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "your white Tamer played"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OT")),
            "opponent's Tamer played for free"
        );
        // memory: digivolve cost 2 (Morphomon special line) + play cost 2 for the Tamer = -4 net.
        assert_eq!(
            c.memory,
            mem_before - 4,
            "Digi 2 and Tamer 2 were paid (Q2840)"
        );
    }

    // Inherited [Opponent's Turn]: switch the attack onto your [Eosmon].
    #[test]
    fn inherited_switches_attack_to_your_eosmon() {
        // A top that buries Eosmon (the inherited carrier) — name NOT Eosmon, so the switch target
        // is the OTHER Eosmon on the board.
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = game();
        g.turn = 1; // opponent's turn
        g.memory = -8; // p1's turn → memory on p1's side (else the turn would auto-end)
        // p0 (defender) has: a carrier with Eosmon buried (iid 1), and a plain Eosmon (iid 2).
        g.players[0].battle.push(inst(1, &["BT17-074", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT17-074"])); // a field Eosmon = switch target
        // p1 (attacker) attacks the player.
        g.players[1].battle.push(inst(10, &["T-TOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut switched = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    switched = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            switched,
            "the defender could switch the attack onto their [Eosmon]"
        );
        let _ = e.committed();
    }
    #[test]
    fn failed_own_play_does_not_offer_opponent_play() {
        let reg = Registry::new(vec![&CARD, &MORPHOMON, &WHITE_TAMER, &OPP_TAMER, &FILLER]);
        let mut g = game();
        g.cant_play_tamer_by_effect = Some(0); // synthetic public prohibition
        g.players[0].battle.push(inst(1, &["T-MOR"]));
        g.players[0].hand = vec!["BT17-074".into(), "T-WT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            assert_eq!(
                d.chooser, 0,
                "no opponent benefit when the selected play actually fails"
            );
            r = e.answer_choice(match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                kind => panic!("unexpected question: {kind:?}"),
            });
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 6, "only the digivolution was paid");
        assert_eq!(c.players[0].battle.len(), 1);
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WT".to_string())
        );
        assert_eq!(c.players[1].hand, vec!["T-OT".to_string()]);
        assert!(c.players[1].battle.is_empty());
    }
}
