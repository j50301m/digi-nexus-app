//! BT19-058 SkullKnightmon（スカルナイトモン） — Black/Purple Digimon / Lv.4 / DP 4000 / play cost 4 / Champion /
//!   Virus / [Undead]/[Twilight].
//! Digivolve: Black/Purple Lv.3: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!           attack to target it instead.)
//!         [On Deletion] ＜Save＞
//! Inherited: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-058",
    name: "スカルナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::TWILIGHT],
    properties: &[Property::Blocker],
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
            "[On Deletion] ＜Save＞",
            "【消滅時】≪セーブ≫",
            "【消滅時】《儲存》",
            "【消灭时】《保存》",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| save_on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn two_digivolve_lines_or_split() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        assert_eq!(CARD.digivolve.len(), 2);
    }

    // Printed ＜Blocker＞ on the active top.
    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-058"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // Inherited ＜Blocker＞: buried → grants the carrier ＜Blocker＞ (the printed icon is also there, so
    // test inherited separately by burying under a non-Blocker top).
    #[test]
    fn inherited_blocker_as_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-058", "T-TOP"])); // top = Topmon, under = SkullKnightmon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "buried → ＜Blocker＞"
        );
    }

    // [On Deletion] ＜Save＞: a deleted SkullKnightmon may be placed under a pre-existing Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's SkullKnightmon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        let mut sk = inst(1, &["BT19-058"]);
        sk.suspended = true; // the attack target
        g.players[0].battle.push(sk);
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 9000 DP > 4000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.first().expect("Tamer destination"),
                ])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-058"),
            "SkullKnightmon ＜Save＞d under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-058"),
            "saved card not left in trash"
        );
    }
}
