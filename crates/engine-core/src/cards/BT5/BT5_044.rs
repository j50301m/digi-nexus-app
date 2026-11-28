//! BT5-044 Sakuyamon（サクヤモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Shaman], Data.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [Opponent's Turn] When an opponent's Digimon moves from the breeding area to the battle
//!         area, it gains ＜Security Attack -3＞ (This Digimon checks 3 fewer security cards) for the
//!         turn.
//!         [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1328, Q1329, §6-4.

use crate::cards::prelude::*;

fn on_opponent_moves(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Opponent's Turn] + "an OPPONENT's Digimon moved": gate BOTH the turn (`[Opponent's Turn]`)
    // and the mover's side (the moved Digimon's owner is not Sakuyamon's controller). Today only a
    // player moves their OWN Digimon on their OWN turn, so the two checks coincide — but the
    // `[Opponent's Turn]` qualifier is explicit, so check the turn too (robust against a future card
    // that moves the opponent's Digimon on your turn). (The broadcast sweep already skips the mover's
    // own [When Moving]; this is a separate instance reacting.)
    if ctx.game.turn() == ctx.controller || owner == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::SecurityAttack(-3),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-044",
    name: "サクヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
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
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When an opponent's Digimon moves from the breeding area to the battle area, it gains ＜Security Attack -3＞ (This Digimon checks 3 fewer security cards) for the turn.",
            "【相手のターン】相手のデジモンが育成エリアからバトルエリアに移動したとき、このターンの間、そのデジモンに≪セキュリティアタック-3≫（このデジモンがチェックするセキュリティの枚数-3）を与える。",
            "【對方回合】對方的數碼寶貝從育成區移動到戰鬥區時，在這個回合，造成該數碼寶貝《安全區攻擊-3》（此數碼寶貝進行確認安全區的張數-3）。",
            "【对方的回合】当对方的数码宝贝从养成区移动至战斗区时，本回合中，给与该数码宝贝《安防攻击-3》（此数码宝贝判定安防卡牌的张数-3）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigimonMovesToBattle,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_opponent_moves(ctx),
        },
    )],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] card whose effect performs the breeding→battle move (the BT1-089 Op choke), so the
    // test drives the move without the phase/mode-pick dance — same as conditional_grants_tests::M2_MOVE_TRIGGER.
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static MOVER: CardDef = CardDef {
        number: "T-MOV",
        name: "Movmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 13000-DP Security Digimon: it BEATS Sakuyamon (11000) at full DP, but the [Your Turn]
    // -3000 debuff drops it to 10000 so the attacker wins — proving the SecurityMod is decisive.
    static SEC: CardDef = CardDef {
        number: "T-S",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Player 1 (turn player) moves their breeding Lv.3 to battle. Player 0's Sakuyamon — the
    // OPPONENT of the mover — grants the moved Digimon ＜Sec A. -3＞ (Q1328 broadcast).
    #[test]
    fn opponent_move_grants_security_attack_minus_three() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER]);
        let mut g = Game::new();
        g.turn = 1; // player 1's turn — Sakuyamon (p0)'s [Opponent's Turn] window is live
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-044")); // p0's Sakuyamon (opponent of the mover)
        g.players[1].battle.push(on_field(2, "T-TRIG")); // p1's mover-trigger
        g.players[1].breeding.push(on_field(50, "T-MOV")); // p1's breeding Lv.3
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 50, Property::SecurityAttack(-3)),
            "the moved opponent Digimon gained ＜Security Attack -3＞ from Sakuyamon"
        );
    }

    // YOUR OWN breeding→battle move does NOT trigger Sakuyamon (it's "an opponent's Digimon").
    #[test]
    fn own_move_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER]);
        let mut g = Game::new();
        g.turn = 0; // Sakuyamon's controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-044"));
        g.players[0].battle.push(on_field(2, "T-TRIG"));
        g.players[0].breeding.push(on_field(50, "T-MOV"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert!(
            !crate::has_keyword(e.committed(), &reg, 50, Property::SecurityAttack(-3)),
            "your own move is not an opponent's move → no grant"
        );
    }

    // [Your Turn] box2: Sakuyamon (11000, its PRINTED-top SecurityMod live as the stack TOP)
    // attacks the player; p1's 13000 Security Digimon is debuffed to 10000, so the attacker WINS.
    #[test]
    fn your_turn_debuffs_opponent_security() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![on_field(1, "BT5-044")]; // Sakuyamon TOP → SecurityMod live
        g.players[1].security = vec!["T-S".into()]; // 13000 → 10000 after -3000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 11000 attacker survives — the 13000 Security Digimon was debuffed to 10000"
        );
        assert!(c.players[1].security.is_empty());
    }
}
