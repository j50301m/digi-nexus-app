//! BT20-017 Jesmon（ジエスモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Data / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 【登場時】【進化時】「アト＆ルネ＆ポル」（デジモン・白・DP6000・≪再起動≫≪ブロッカー≫≪デコイ《赤》/《黒》≫）トークン1体を登場できる。【自分のターン】[ターンに1回]他の自分のデジモンが登場したとき、DP8000以下の相手のデジモン1体を消滅させる。その後、自分のデジモン1体でアタックできる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_017::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt20_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_017::TOKEN_GATE;

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: optionally play 1 [Atho, René & Por] Token.
fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT20-AthoReneAndPor".to_string(),
        count: 1,
    }]))
}

/// `[Your Turn][Once Per Turn]` `When::WhenPlayed`: when one of your OTHER Digimon is played, delete 1
/// opponent Digimon ≤8000 DP, then 1 of your Digimon may attack.
fn on_other_digimon_played(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "any of YOUR OTHER Digimon are played" — own side, NOT this Jesmon.
        if *player != ctx.controller || ctx.self_iid.clone() == Some(iid.clone()) {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's Digimon with 8000 DP or less."
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        may_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| may_attack(ctx)))
    }
}

fn may_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = able_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-017",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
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
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 [Atho, René & Por] Token. (Digimon/White/6000 DP/＜Reboot＞＜Blocker＞＜Decoy(Red)/(Black)＞)",
                "【登場時】【進化時】「アト＆ルネ＆ポル」（デジモン・白・DP6000・≪再起動≫≪ブロッカー≫≪デコイ《赤》/《黒》≫）トークン1体を登場できる。",
                "【登場時】【進化時】1隻「阿多＆勒內＆波爾」（數碼寶貝・白・DP6000・《再起動》《格擋》《誘餌《紅》/《黑》》）的指示物可以登場。",
                "【登场时】【进化时】可以登场1只“阿多&勒内&波尔”（数码宝贝·白色·DP6000·《重启》《阻挡者》《诱饵<红色>/<黑色>》）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your other Digimon are played, delete 1 of your opponent's Digimon with 8000 DP or less. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場したとき、DP8000以下の相手のデジモン1体を消滅させる。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場時，消滅對方1隻DP值8000以下的數碼寶貝。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场时，消灭对方1只DP不高于8000的数码宝贝。此后，可以用我方的1只数码宝贝进行攻击。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_digimon_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt20_athoreneandpor::CARD as ATHO_TOKEN;

    static RED5: CardDef = CardDef {
        number: "T-RED5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A cheap friendly Digimon played from hand to trigger the [Your Turn] box.
    static FRIEND: CardDef = CardDef {
        number: "T-FRI",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // ≤8000 → deletable
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // >8000 → survives
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): digivolve onto a Lv.5 → say YES to the
    // token gate, creating 1 [Atho, René & Por] Token. The token entering the field is "another of
    // your Digimon played", so Jesmon's [Your Turn][OPT] box ALSO fires (correct — a Token is a
    // Digimon): with no opponent Digimon to delete, only its "1 of your Digimon may attack" gate
    // appears, which we DECLINE. Distinguish the two yes/no gates by their authored label so we
    // accept only the token gate.
    #[test]
    fn when_digivolving_creates_token() {
        let reg = Registry::new(vec![&CARD, &RED5, &ATHO_TOKEN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED5"]));
        g.players[0].hand = vec!["BT20-017".into()];
        g.players[0].deck = vec!["T-RED5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // Say YES only to the token gate; decline the [Your Turn] box's "may attack" gate.
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let is_token_gate = d
                        .prompt
                        .label
                        .as_ref()
                        .is_some_and(|l| l.en == TOKEN_GATE.en);
                    e.answer_choice(Answer::Bool(is_token_gate))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-AthoReneAndPor")),
            "the [Atho, René & Por] Token entered the field"
        );
    }

    // box0 [On Play]: say YES to the token gate → 1 [Atho, René & Por] Token enters. The token itself
    // triggers the [Your Turn][OPT] box too (a Digimon played); decline its "may attack" gate.
    #[test]
    fn on_play_creates_token() {
        let reg = Registry::new(vec![&CARD, &ATHO_TOKEN]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-017".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let is_token_gate = d
                        .prompt
                        .label
                        .as_ref()
                        .is_some_and(|l| l.en == TOKEN_GATE.en);
                    e.answer_choice(Answer::Bool(is_token_gate))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-AthoReneAndPor")),
            "the [Atho, René & Por] Token entered the field"
        );
    }

    // [Your Turn][OPT]: when another of your Digimon is played, delete a ≤8000 opp (the 11000 survives)
    // then may attack (decline here).
    #[test]
    fn other_played_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &RED5, &FRIEND, &OPP_LOW, &OPP_HIGH]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED5", "BT20-017"])); // Jesmon on the field
        g.players[0].hand = vec!["T-FRI".into()]; // the OTHER Digimon to play
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        g.players[1].battle.push(inst(11, &["T-OHI"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) || options.contains(&11) =>
                {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤8000 offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert_eq!(e.game().players[1].trash, vec!["T-OLO"]);
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 opp survives"
        );
    }

    #[test]
    fn digivolving_without_token_does_not_trigger_other_play() {
        let reg = Registry::new(vec![&CARD, &RED5, &OPP_LOW]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED5"]));
        g.players[0].hand = vec!["BT20-017".into()];
        g.players[0].deck = vec!["T-RED5".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut delete_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the token
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    delete_offered = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(!delete_offered, "no other Digimon was played");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the opp survives"
        );
    }
}
