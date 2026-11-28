//! EX7-046 Jazarichmon（ジャザリッヒモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data, [Machine Dragon].
//! Digivolve: Black/Red Lv.4: Cost 3 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [When Digivolving] If your opponent has no level 5 or higher Digimon, gain 1 memory.
//! [Inherited] [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may
//!   change the attack target to this Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_046::DEDIGIV_PICK;
use crate::decision::prompt::catalog::ex7_046::REDIRECT_GATE;

/// `[On Play]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_play_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[When Digivolving]`: if the opponent has NO level 5+ Digimon, gain 1 memory.
fn when_digivolving_gain_memory(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let has_level5_plus = ctx.game.battle(opp).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && d.is_level_at_least(5))
    });
    if has_level5_plus {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited `[Opponent's Turn][Once Per Turn]` `When::WhenOpponentAttacks`: you may change the attack
/// target to the CARRIER (this Digimon).
fn inherited_redirect_to_self(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking {
        iid: attacker,
        target,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    // Self can't redirect an attack it is itself making; redirecting to the CURRENT target is no change.
    if *attacker == me || matches!(target, AttackTarget::Digimon(t) if *t == me) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-046",
    name: "ジャザリッヒモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    // §4-24 dual-colour Black/Red Lv.4 cost 3 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    effect_texts: &[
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
                "[On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体を≪退化1≫。",
                "【登場時】將對方1隻數碼寶貝《退化1》。",
                "【登场时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If your opponent has no level 5 or higher Digimon, gain 1 memory.",
                "【進化時】Lv.5以上の相手のデジモンがいないなら、メモリー+1。",
                "【進化時】若場上不存在對方Lv.5以上的數碼寶貝，記憶體+1。",
                "【进化时】若对方场上不存在Lv.5或更高等级的数码宝贝，则内存值+1。",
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
                run: |ctx| on_play_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_gain_memory(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect_to_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // The BLACK Lv.4 base the printed digivolve line requires.
    static BLACK4: CardDef = CardDef {
        number: "T-BLK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: ＜De-Digivolve 1＞ the chosen opponent.
    #[test]
    fn on_play_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &OPP5, &UNDER]);
        let mut g = base_game();
        g.memory = 10; // above the play cost of 7
        g.players[0].hand = vec!["EX7-046".into()];
        g.players[1].battle.push(inst(20, &["T-U", "T-O5"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("still on the field");
        assert_eq!(
            foe.stack(),
            vec!["T-U".to_string()],
            "＜De-Digivolve 1＞ trashed the Lv.5 top"
        );
    }

    // [When Digivolving]: opponent has NO level-5+ Digimon → gain 1 memory.
    #[test]
    fn when_digivolving_gains_memory_when_opponent_has_no_level5_plus() {
        let reg = Registry::new(vec![&CARD, &OPP4, &BLACK4]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost of 3
        g.players[0].battle.push(inst(1, &["T-BLK4"], false));
        g.players[0].hand = vec!["EX7-046".into()];
        g.players[0].deck = vec!["T-BLK4".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(20, &["T-O4"], false)); // only a Lv.4
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        // The digivolve itself pays its cost 3 FIRST (10 → 7), then this box's +1 lands on top.
        assert_eq!(
            crate::memory_from(c, 0),
            8,
            "digivolve cost 3 paid (10 → 7), then gained 1 memory (no Lv.5+ opponent) → 8"
        );
    }

    // REVERT-PROOF: with a Lv.5 opponent present, the memory is NOT gained.
    #[test]
    fn when_digivolving_no_memory_when_opponent_has_level5() {
        let reg = Registry::new(vec![&CARD, &OPP5, &BLACK4]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLK4"], false));
        g.players[0].hand = vec!["EX7-046".into()];
        g.players[0].deck = vec!["T-BLK4".into()];
        g.players[1].battle.push(inst(20, &["T-O5"], false)); // a Lv.5 present
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        // Only the digivolve cost 3 is paid (10 → 7); no +1, since the opponent has a Lv.5+ Digimon.
        assert_eq!(
            crate::memory_from(c, 0),
            7,
            "no memory gained while the opponent has a Lv.5+ Digimon"
        );
    }

    // Inherited [Opponent's Turn]: when an opponent Digimon attacks, redirect the attack to the carrier
    // (buried Jazarichmon's host). The carrier (11000 DP) then wins the redirected battle.
    #[test]
    fn inherited_redirects_attack_to_self_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP4]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn (p1 attacks; p0 carries the box)
        g.memory = -3; // must NOT read as "on p0's side" or the attack-legality turn-end gate fires
        // Jazarichmon buried under a host (iid 5) on the controller's board.
        g.players[0]
            .battle
            .push(inst(5, &["EX7-046", "T-HOST"], false));
        g.players[1].battle.push(inst(9, &["T-O4"], false)); // the opponent attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the attacker was redirected onto the carrier and lost the battle (4000 < 11000)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the carrier survives"
        );
    }

    // Redirecting to the current target is no change → skipped (the attack already targets the
    // carrier directly, so it must be suspended to be a legal Digimon-target declaration).
    #[test]
    fn no_redirect_when_already_targeting_self() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP4]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0]
            .battle
            .push(inst(5, &["EX7-046", "T-HOST"], true)); // suspended — attackable
        g.players[1].battle.push(inst(9, &["T-O4"], false));
        let mut e = Engine::new(g, &reg);
        // Empty script: if the gate fired despite already targeting the carrier, act_scripted would
        // panic on an unpredicted pause — that IS the regression signal here.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Digimon(5),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the attacker (4000 DP) lost to the carrier (11000 DP)"
        );
        assert!(c.players[0].battle.iter().any(|i| i.iid == 5));
    }
}
