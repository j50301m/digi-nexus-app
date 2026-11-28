//! BT2-071 Wizardmon（ウィザーモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, [Wizard], Data.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [All Turns] If you have a yellow Digimon in play, this Digimon gains ＜Retaliation＞.
//!         (When this Digimon is deleted after losing a battle, delete the Digimon it was
//!         battling.)
//!         [On Deletion] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-071",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::WIZARD],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
                    d.has_color(Color::Yellow)
                })
            },
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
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

    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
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

    #[test]
    fn gains_retaliation_with_a_yellow_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &PURPLE]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-071"], false));
        g.players[0].battle.push(inst(2, &["T-YEL"], false)); // yellow Digimon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // Regression: "a yellow Digimon in play" is the Digimon's CURRENT colour. A
    // printed-purple Digimon an effect made yellow (§2-2 gained colour, Q1728) IS yellow →
    // ＜Retaliation＞. (The printed read answered "purple" and withheld it.)
    #[test]
    fn gains_retaliation_with_a_digimon_that_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-071"], false));
        let mut ally = inst(2, &["T-PUR"], false); // printed PURPLE
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn no_retaliation_without_a_yellow_digimon() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-071"], false));
        g.players[0].battle.push(inst(2, &["T-PUR"], false)); // no yellow
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn deletion_draws_one() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false)];
        g.players[1].battle = vec![inst(2, &["BT2-071"], true)]; // suspended target, no yellow ⇒ no Retaliation
        g.players[1].deck = vec!["T-JNK".into(); 2];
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
            "Wizardmon deleted"
        );
        assert_eq!(c.players[1].hand.len(), 1, "drew 1 on deletion");
    }
}
