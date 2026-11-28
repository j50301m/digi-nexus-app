//! BT10-013 Shoutmon X5（シャウトモンX5） — Red/Black Digimon, Lv.5, DP 10000, play cost 10, Ultimate,
//! [Composite]/[Xros Heart], Data.
//! Digivolve: Red Lv.4: Cost 4 / Black Lv.4: Cost 4.
//! Effect: ＜Security Attack +1＞
//!         ＜Blocker＞
//!         ＜Material Save 3＞ (When this Digimon would be deleted, you may place 3 cards in this
//!           Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!           Tamers.)
//!         [Special Play Condition] DigiXros -2:
//!           [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons] × [Sparrowmon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: 2-colour line = TWO single-colour OR lines (Red Lv.4 cost 4 / Black Lv.4 cost 4).
//! - constant keywords: ＜Security Attack +1＞ (`Property::SecurityAttack(1)`) + ＜Blocker＞.
//! - ＜Material Save 3＞ (M2): `Property::MaterialSave(3)` icon + a `When::WouldBeDeletedSelf` body via
//!   `common::material_save(ctx, 3, ..)` (place 3 matching DigiXros under-cards under a Tamer, then
//!   the deletion proceeds — non-preventing).
//! - DigiXros -2: five named max-1 slots.

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt10_013::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt10_013::MAT_SAVE_PROMPT;

fn material_save_3(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 3, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-013",
    name: "シャウトモンX5",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    properties: &[
        Property::SecurityAttack(1),
        Property::Blocker,
        Property::MaterialSave(3),
    ],
    // DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons] × [Sparrowmon].
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スパロウモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Material Save 3＞ (When this Digimon would be deleted, you may place 3 cards in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
            "≪マテリアルセーブ3≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード3枚を自分のテイマー1体の下に置ける）",
            "《儲存資料3》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的3張進化元卡放置在我方1隻馴獸師下面）",
            "《素材保存3》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的3张进化源卡牌置于我方1张驯兽师的下方）",
        ),
    }],
    effects: &[Effect::new(
        When::WouldBeDeletedSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| material_save_3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static DORU: CardDef = CardDef {
        number: "T-DO",
        name: "ドルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Constant keywords present.
    #[test]
    fn has_security_attack_and_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-013"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Security Attack +1＞"
        );
    }

    // ＜Material Save 3＞: save 3 matching under-cards under a Tamer when deleted; deletion proceeds.
    #[test]
    fn material_save_3_saves_matching_under_cards() {
        // X5 over two DigiXros materials ([Shoutmon] + [Dorulumon]) + a Tamer.
        let deleter = del_card();
        let reg = Registry::new(vec![&CARD, &SHOUT, &DORU, &TAMER, deleter]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's X5
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "T-DO", "BT10-013"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], false));
        g.players[1].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                // ＜Material Save＞ 3 → save both under-cards (offsets 0,1).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        let c = e.committed();
        assert!(c.players[0].battle.iter().all(|i| i.iid != 1), "X5 deleted");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "[Shoutmon] saved under Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-DO"),
            "[Dorulumon] saved under Tamer"
        );
    }

    fn del_card() -> &'static CardDef {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        &DELETER
    }
}
