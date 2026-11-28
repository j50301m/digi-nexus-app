//! BT15-017 Phoenixmon（ホウオウモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / digivolve Red 3 from Lv.5 /
//!   Mega / Vaccine / [Holy Beast].
//! Effect: [On Play][On Deletion] If your opponent has 3 or fewer security cards, delete 1 of their
//!           Digimon with the lowest DP. If they have 4 or more, trash the top card of their security
//!           stack.
//!         [When Digivolving] You may play 1 red Digimon card with 5000 DP or less or 1 red Tamer card
//!           from your hand without paying the cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_017::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt15_017::PLAY_GATE;

/// "1 red Digimon card with 5000 DP or less OR 1 red Tamer card" in hand.
fn red_digimon_le5000_or_red_tamer(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Red)
        && match d.printed_card_type() {
            CardType::Digimon => d.is_dp_at_most(5000),
            CardType::Tamer => true,
            _ => false,
        }
}

fn on_play_or_deletion(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(1 - ctx.controller) <= 3 {
        let opponents = ctx.all_digimons(Filter::opponent_digimon());
        // A DP-less card neither sets nor ties the minimum (§2-5-3).
        let min_dp = CardNumber::lowest(opponents.iter().map(|iid| ctx.dp(iid)));
        if min_dp.exists() {
            let lowest = opponents
                .into_iter()
                .filter(|iid| ctx.dp(iid) == min_dp)
                .collect();
            if let Some(iid) = ctx
                .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
                .first()
                .cloned()
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::Delete { iid }],
                    |ctx, _| trash_if_four_security(ctx),
                ));
            }
        }
    }
    trash_if_four_security(ctx)
}

fn trash_if_four_security(ctx: &Ctx) -> RunResult {
    let player = 1 - ctx.controller;
    Ok(if ctx.game.security_len(player) >= 4 {
        Outcome::Sequence(vec![Op::TrashSecurityTop { player, n: 1 }])
    } else {
        Outcome::Nothing
    })
}

fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        red_digimon_le5000_or_red_tamer,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-017",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] If your opponent has 3 or fewer security cards, delete 1 of their Digimon with the lowest DP. If they have 4 or more, trash the top card of their security stack.",
                "【登場時】【消滅時】相手のセキュリティが3枚以下なら、最もDPの低い相手のデジモン1体を消滅させる。相手のセキュリティが4枚以上なら、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【消滅時】若對方安全區卡片在3張以下，消滅對方1隻DP值最低的數碼寶貝。若對方安全區卡片在4張以上，從對方安全區最上面廢除1張卡片。",
                "【登场时】【消灭时】若对方持有的安防卡牌不多于3张，则消灭对方1只DP最低的数码宝贝。若对方持有4张或更多安防卡牌，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 red Digimon card with 5000 DP or less or 1 red Tamer card from your hand without paying the cost.",
                "【進化時】自分の手札から、赤のDP5000以下のデジモンカードか赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張紅色DP值5000以下的數碼寶貝卡或紅色馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张DP不高于5000的红色数码宝贝卡牌或1张红色驯兽师卡牌。",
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
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_SMALL: CardDef = CardDef {
        number: "T-RS",
        name: "RedSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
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

    // [On Play] opp ≤3 security → delete the lowest-DP opponent (the 2000; the 10000 survives).
    #[test]
    fn on_play_low_security_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-017".into()];
        g.players[1].security = vec!["T-FILL".into(); 2]; // ≤3
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OHI"])); // 10000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest-DP opponent is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-DP opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the high-DP opponent survives"
        );
    }

    // [On Play] opp ≥4 security → trash the top of their security stack.
    #[test]
    fn on_play_high_security_trashes_top() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-017".into()];
        g.players[1].security = vec!["T-FILL".into(); 4]; // ≥4
        g.players[1].battle.push(inst(10, &["T-OLO"])); // a deletable Digimon — but the ≥4 branch trashes security instead
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "top of opponent security trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no Digimon deleted (≥4 branch)"
        );
    }

    // [When Digivolving] free-play: play a red Digimon with DP ≤5000 from hand for free.
    #[test]
    fn when_digivolving_plays_red_le_5000() {
        let reg = Registry::new(vec![&CARD, &RED5, &RED_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"])); // Lv.5 red source
        g.players[0].hand = vec!["BT15-017".into(), "T-RS".into()]; // a 4000 red Digimon to play
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-RS".into()]; // ≤3 security so the [On Deletion] half is unrelated
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the 4000 red Digimon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RS")),
            "the red Digimon (DP ≤5000) was played free via [When Digivolving]"
        );
    }

    static KILLER: CardDef = CardDef {
        number: "T-KILL17",
        name: "Killmon17",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion] opp ≤3 security → delete the lowest-DP opponent Digimon.
    #[test]
    fn on_deletion_low_security_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack and delete Phoenixmon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-017"]));
        g.players[0].battle[0].suspended = true;
        g.players[1].battle.push(inst(20, &["T-KILL17"]));
        // p0's OPPONENT is p1; p1's security count matters for the delete-vs-trash branch.
        g.players[1].security = vec!["T-OLO".into(); 2]; // ≤3
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OHI"])); // 10000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest-DP opponent is offered");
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP opponent Digimon deleted by the [On Deletion] box"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the high-DP opponent survives"
        );
    }
}
