//! BT2-070 Tapirmon（バクモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Holy Beast], Vaccine.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Deletion] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` self-trigger (`When::OnDeletion`): when this Digimon is deleted, the controller
//! draws 1 (`Op::Draw { n: 1 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-070",
    name: "バクモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[On Deletion] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）",
            "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p0 attacks p1's suspended Tapirmon and deletes it → Tapirmon's controller (p1) draws 1.
    #[test]
    fn deletion_draws_one() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false)];
        g.players[1].battle = vec![inst(2, &["BT2-070"], true)]; // suspended target
        g.players[1].deck = vec!["T-JNK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "Tapirmon deleted"
        );
        assert_eq!(c.players[1].hand.len(), 1, "drew 1");
        assert_eq!(c.players[1].deck.len(), 2);
    }
}
