//! BT5-065 Shademon（シェイドモン） — Black Digimon, Lv.4, DP 5000, play cost 6, Champion, [Unidentified],
//! Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//!         ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [Your Turn] This Digimon can't attack.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1339.

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-065",
    name: "シェイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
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
        id: "security-r0",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, play this card without paying its memory cost.",
            "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
            "【安全區】對戰結束時，此卡不需耗費消耗值即可登場。",
            "【安防】当战斗结束时，不支付费用登场此卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| play_at_end_of_battle(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A weaker attacker that loses the §13-1-8-3 security battle to Shademon (5000).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // O3: a 4000 attacker hits p1's security; the revealed Shademon (5000) wins the security
    // battle (deleting the attacker), then is played to p1's field for free (not trashed).
    #[test]
    fn security_battle_then_play_for_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50; // the played Shademon must not reuse the attacker's iid
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // p0 attacker (4000)
        g.players[1].security = vec!["BT5-065".into()];
        let mut e = Engine::new(g, &reg);
        // Shademon has no [On Play], so the whole attack resolves without a decision.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // attacker lost the security battle
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT5-065")),
            "Shademon was played to the field at end of battle"
        );
        assert!(
            c.players[1].trash.iter().all(|x| x != "BT5-065"),
            "not trashed"
        );
        assert_eq!(c.players[1].security.len(), 0); // the security card was consumed
    }

    // [Your Turn] can't attack, once on the field.
    #[test]
    fn cannot_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT5-065"]));
        g.players[1].security = vec!["T-ATK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle // restricted ⇒ no-op
        );
        assert!(!e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().players[1].security.len(), 1);
    }
}
