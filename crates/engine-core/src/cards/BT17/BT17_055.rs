//! BT17-055 Infermon（インフェルモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Unknown / [Unidentified].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, 1 of their Digimon
//!   with a play cost of 8 or less can't attack players until the end of their turn.
//! [Inherited] [All Turns] [Once Per Turn] When another of your Digimon with [Diaboromon] in its name
//!   is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! References: Q2809.

use crate::card_query::catalog::bt17_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_055::CANT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt17_055::DEDIGIVOLVE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // ＜De-Digivolve 1＞ 1 opponent Digimon.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    if ops.is_empty() {
        restrict_small_opponent(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            restrict_small_opponent(ctx)
        }))
    }
}

fn restrict_small_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(8),
        false,
        &CANT_ATTACK_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::AttackPlayers,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

fn inherited_diaboromon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "ANOTHER of YOUR Digimon" — the controller's, excluding the carrier itself.
        if player != ctx.controller || Some(iid.clone()) == ctx.self_iid.clone() {
            return false;
        }
        // "with [Diaboromon] in its name" — the played Digimon's effective name.
        if !ctx.matches_name(iid, &query::NAME_CONTAINS_DIABOROMON) {
            return false;
        }
        true
    })
}

fn inherited_diaboromon_played(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-055",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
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
                "[When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, 1 of their Digimon with a play cost of 8 or less can't attack players until the end of their turn.",
                "【進化時】相手のデジモン1体を≪退化1≫。その後、相手のターン終了まで、登場コスト8以下の相手のデジモン1体はプレイヤーにアタックできない。",
                "【進化時】將對方1隻數碼寶貝《退化1》。之後，在對方回合結束前，對方1隻登場消耗值8以下的數碼寶貝無法攻擊玩家。",
                "【进化时】将对方的1只数码宝贝《退化1》。此后，直到对方的回合结束为止，对方1只登场费用不高于8的数码宝贝无法攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When another of your Digimon with [Diaboromon] in its name is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]名称に「ディアボロモン」を含む他の自分のデジモンが登場したとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方其他名稱包含「超惡魔獸」的數碼寶貝登場時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方其它名称中包含“超恶魔兽”的数码宝贝登场时，将对方的1只数码宝贝《退化1》。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    inherited_diaboromon_played_trigger,
                )),
                run: |ctx| inherited_diaboromon_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DIABO: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: De-Digivolve an opponent Digimon, then bar a ≤8-cost Digimon from attacking
    // players.
    #[test]
    fn when_digivolving_dedigivolves_and_bars_attack() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT17-055".into()];
        g.players[0].deck = vec!["T-S4".into(); 5];
        // Opponent Digimon with a digivolution card (so De-Digivolve removes the top).
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPUND", "T-OPPTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPUND"),
            "the opponent Digimon was De-Digivolved (top removed)"
        );
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::AttackPlayers))),
            "the ≤8-cost Digimon can't attack players"
        );
    }

    // Inherited [All Turns][OPT]: when another of your [Diaboromon]-name Digimon is played, De-Digivolve
    // an opponent Digimon.
    #[test]
    fn inherited_diaboromon_played_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &SRC4, &DIABO, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // Infermon buried under a carrier (its inherited box is live for p0).
        g.players[0].battle.push(inst(1, &["BT17-055", "T-S4"]));
        g.players[0].hand = vec!["T-DIA".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPUND", "T-OPPTOP"]));
        let mut e = Engine::new(g, &reg);
        // Play the [Diaboromon]-name Digimon.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPUND"),
            "the inherited [Diaboromon]-played De-Digivolve removed the top"
        );
    }
}
