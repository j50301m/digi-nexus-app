//! BT19-059 DeadlyAxemon（デッドリーアックスモン） — Black/Purple Digimon / Lv.4 / DP 4000 / play cost 4 / Champion /
//!   Virus / [Dark Animal]/[Twilight].
//! Digivolve: Black/Purple Lv.3: Cost 3.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it was battling.)
//!         [On Deletion] ＜Save＞
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-059",
    name: "デッドリーアックスモン",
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
    traits: &[crate::TypeTrait::DARK_ANIMAL, crate::TypeTrait::TWILIGHT],
    properties: &[Property::Retaliation],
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
            grants: &[Modifier::Keyword(Property::Reboot)],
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

    // Printed ＜Retaliation＞ on the active top.
    #[test]
    fn printed_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-059"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // Inherited ＜Reboot＞: buried → grants the carrier ＜Reboot＞ (the carrier has no printed ＜Reboot＞).
    #[test]
    fn inherited_reboot_as_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-059", "T-TOP"])); // top = Topmon, under = DeadlyAxemon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "buried → ＜Reboot＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "＜Retaliation＞ is printed (top-only), not inherited"
        );
    }

    // [On Deletion] ＜Save＞: a deleted DeadlyAxemon may be placed under a pre-existing Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        let mut ax = inst(1, &["BT19-059"]);
        ax.suspended = true; // the attack target
        g.players[0].battle.push(ax);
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
            tamer.stack().iter().any(|x| x == "BT19-059"),
            "DeadlyAxemon ＜Save＞d under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-059"),
            "saved card not left in trash"
        );
    }
}
