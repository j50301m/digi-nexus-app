//! ST3-13 Heaven's Gate（ヘブンズゲート） — Yellow Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] All of your Digimon and Security Digimon get +5000 DP for the
//!           turn. Then add this card to its owner's hand.
//!
//! [Main]: choose 1 of your field Digimon, +3000 DP `ThisTurn` (`Op::ModifyDp`).
//! [Security]: "your Digimon" (field) get +5000 each via a mass `Op::ModifyDp`; "your
//! Security Digimon" get +5000 via the one-shot `Op::ModifySecurityDp` (A5, on the
//! remaining security stack — the revealed Heaven's Gate is being resolved, not a
//! Security Digimon). "Then add this card to its owner's hand" = M3
//! `Op::ReturnThisSecurityCard` LAST (after the buffs), which suppresses the §13-1-8-4
//! trash and puts the card into the defender's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_13::BUFF_PROMPT;

/// [Main]: +3000 DP for the turn to 1 of your Digimon.
fn main_buff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: 3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// [Security]: +5000 to all your Digimon and Security Digimon for the turn, then return
/// this card to its owner's hand.
fn sec_buff(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 5000,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::ThisTurn,
    }];
    ops.push(Op::ModifySecurityDp {
        player: ctx.controller,
        delta: 5000,
        duration: Duration::ThisTurn,
    });
    ops.push(Op::ReturnThisSecurityCard); // "Then add this card to its owner's hand."
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST3-13",
    name: "ヘブンズゲート",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gets +3000 DP for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000する。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] All of your Digimon and Security Digimon get +5000 DP for the turn. Then add this card to its owner's hand.",
                "【セキュリティ】このターンの間、自分のデジモンとセキュリティデジモン全てのDPを+5000する。その後、このカードを手札に加える。",
                "【安全區】此回合內，我方的數碼寶貝和安全區數碼寶貝全體的DP值+5000。之後，將這張卡片加入手牌。",
                "【安防】本回合中，我方所有数码宝贝及安防数码宝贝的DP+5000。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| sec_buff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn has_dp_buff(g: &Game, reg: &Registry, inst: &Instance, delta: i32) -> bool {
        crate::collect_modifiers(g, reg, inst.iid).contains(&Modifier::Dp(delta))
    }

    #[test]
    fn main_buffs_one_of_your_digimon_by_3000() {
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["ST3-13".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // target + §4-22 color source
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only friendly Digimon (iid 1) is the forced +3000 target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert!(has_dp_buff(
            e.committed(),
            &reg,
            &e.committed().players[0].battle[0],
            3000
        ));
    }

    #[test]
    fn security_buffs_then_returns_to_hand() {
        // p0 attacks p1; p1 reveals Heaven's Gate. Its [Security] buffs p1's field Digimon
        // (+5000) and p1's security stack (+5000), then returns itself to p1's hand
        // (NOT trashed).
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-YDG")); // p0 attacker
        g.players[1].battle.push(on_field(20, "T-YDG")); // p1 field Digimon (mass-buff target)
        g.players[1].security = vec!["ST3-13".into()]; // p1's Heaven's Gate
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"ST3-13".to_string())
        ); // returned to hand
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST3-13".to_string())
        ); // NOT trashed
        assert!(has_dp_buff(
            e.committed(),
            &reg,
            &c.players[1].battle[0],
            5000
        )); // field Digimon +5000
        assert_eq!(
            c.players[1]
                .security_buffs
                .iter()
                .map(|b| b.delta)
                .sum::<i32>(),
            5000
        );
    }
}
