//! EX1-009 WarGreymon（ウォーグレイモン） — Red Lv.6 Digimon, DP 12000, play cost 12, Mega, [Dragonkin], Vaccine.
//! Digivolve: cost 4 from a Lv.5 Red.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.)
//!         [When Attacking] When this Digimon attacks a player, if you have a Tamer in play, delete 1
//!         of your opponent's Digimon with ＜Blocker＞.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_009::DELETE_PROMPT;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

fn when_attacking_delete_blocker(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing); // only an attack DECLARED at a player
    };
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing); // "if you have a Tamer in play"
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().has_keyword(Property::Blocker),
            false,
            &DELETE_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "EX1-009",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] When this Digimon attacks a player, if you have a Tamer in play, delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【アタック時】プレイヤーにアタックしたとき、自分のテイマーがいるなら、≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【攻擊時】攻擊玩家時，場上若存在我方馴獸師，消滅對方1隻持有《格擋》的數碼寶貝。",
                "【攻击时】当攻击玩家时，若我方的场上存在驯兽师，消灭对方1只拥有《阻挡者》效果的数码宝贝。",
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
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_delete_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn when_digivolving_grants_self_blitz_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].battle.push(inst(1, &["T-R5"], false));
        g.players[0].hand = vec!["EX1-009".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "gained ＜Blitz＞"
        );
    }

    // [When Attacking] on a player with a Tamer in play → delete the opponent's ＜Blocker＞; the
    // non-blocker survives.
    #[test]
    fn when_attacking_deletes_opponent_blocker_with_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE, &TAMER, &BLOCKER, &PLAIN, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX1-009"], false)); // WarGreymon top (attacker)
        g.players[0].battle.push(inst(2, &["T-TMR"], false)); // a Tamer in play
        g.players[1].security = vec!["T-OPT".into()];
        // suspended so the ＜Blocker＞ can't actually block (keeps the effect-pick the only decision).
        g.players[1].battle.push(inst(10, &["T-BLK"], true)); // ＜Blocker＞ → deletable
        g.players[1].battle.push(inst(11, &["T-PLN"], true)); // no ＜Blocker＞ → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ＜Blocker＞ opponent offered");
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
            "＜Blocker＞ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "non-blocker survives"
        );
    }

    // No Tamer in play → the [When Attacking] delete does not fire (the ＜Blocker＞ survives).
    #[test]
    fn when_attacking_no_tamer_no_delete() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLOCKER, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX1-009"], false));
        g.players[1].security = vec!["T-OPT".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"], true)); // ＜Blocker＞ (suspended), but no Tamer on p0's side
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no Tamer ⇒ the ＜Blocker＞ survives"
        );
    }
}
