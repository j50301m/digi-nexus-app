//! BT5-062 Mekanorimon（メカノリモン） — Black Digimon, Lv.4, DP 6000, play cost 4, Champion, [Machine], Virus.
//! Digivolve: Black Lv.3: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [Your Turn] This Digimon can't attack.
//!         [Opponent's Turn] When this Digimon deletes an opponent's Digimon in battle and
//!         survives, unsuspend it.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-062",
    name: "メカノリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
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
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        // [Your Turn] This Digimon can't attack.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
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
            "[Opponent's Turn] When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend it.",
            "【相手のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
            "【對方回合】此數碼寶貝在對戰階段只消滅對方數碼寶貝時，此數碼寶貝を置為活動狀態。",
            "【对方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // [Opponent's Turn]: only when it is NOT the controller's own turn.
                if ctx.game.turn() == ctx.controller {
                    return Ok(Outcome::Nothing);
                }
                match ctx.self_iid.clone() {
                    Some(iid) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }])),
                    None => Ok(Outcome::Nothing),
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A weak attacker (the opponent's Digimon Mekanorimon blocks & deletes).
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn] can't attack: on the controller's own turn the restriction is live.
    #[test]
    fn cannot_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT5-062"], false));
        g.players[1].security = vec!["T-WK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle // restricted ⇒ illegal declaration, no-op
        );
        assert!(!e.committed().players[0].battle[0].suspended); // never attacked
        assert_eq!(e.committed().players[0].security.len(), 0); // p0's own security untouched
    }

    // [Opponent's Turn] block-win unsuspend: p1 attacks the player, p0 blocks with Mekanorimon
    // (suspends to block, §12-1-7), wins the battle (6000 vs 4000), and the trigger unsuspends it.
    #[test]
    fn unsuspends_after_winning_a_block_battle_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // keep memory on p1's side so the turn doesn't end
        g.players[0].battle.push(stack_of(2, &["BT5-062"], false)); // p0's blocker
        g.players[1].battle.push(stack_of(1, &["T-WK"], false)); // p1's 4000 attacker
        g.players[0].security = vec!["T-WK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with Mekanorimon
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 1)); // attacker deleted in battle
        let mek = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("survivor");
        assert!(
            !mek.suspended,
            "the block-suspend was undone by the trigger"
        );
    }
}
