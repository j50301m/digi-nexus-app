//! BT2-034 Salamon（プロットモン） — Yellow Digimon, Lv.3, DP 2000, play cost 4, Rookie, [Mammal], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Deletion] If you have 3 or fewer security cards, trigger ＜Recovery +1 (Deck)＞.
//!         (Place the top card of your deck on top of your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` (`When::OnDeletion`, self-trigger on the deleted card): gated on the controller
//! having ≤3 security cards at resolution; ＜Recovery +1 (Deck)＞ = `Op::ToSecurityFromDeck{n:1}`.

use crate::cards::prelude::*;

fn on_deletion_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-034",
    name: "プロットモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have 3 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【消滅時】自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
            "【消滅時】我方安全區有3張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【消灭时】当我方持有的安防卡牌不多于3张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_recovery(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Salamon (2000) attacks a suspended 5000 ⇒ it is deleted on its controller's turn; with ≤3
    // security its [On Deletion] places the deck top onto the security stack (+1 card).
    #[test]
    fn recovers_one_when_deleted_with_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-034"], false)); // 2000 attacker (will die)
        g.players[0].security = vec!["T-BIG".into()]; // 1 ≤ 3
        g.players[0].deck = vec!["T-BIG".into()]; // the Recovery source
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true)); // 5000 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "deck top placed on security"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "deck top consumed by Recovery"
        );
    }

    #[test]
    fn no_recovery_with_four_or_more_security() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-034"], false));
        g.players[0].security = vec!["T-BIG".into(); 4]; // 4 > 3 ⇒ no Recovery
        g.players[0].deck = vec!["T-BIG".into()];
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "no Recovery: 4 security stays 4"
        );
        assert_eq!(c.players[0].deck.len(), 1, "deck untouched");
    }
}
