//! BT10-024 MetalGreymon（メタルグレイモン） — Blue Digimon, Lv.5, DP 8000, play cost 7, Ultimate, Virus,
//! [Cyborg]/[Blue Flare].
//! Digivolve: Blue Lv.4: Cost 4.
//! Effect: ＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this
//!           Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!           Tamers.)
//!         [On Play] This Digimon gains ＜Rush＞ for the turn. Then, if DigiXrosing, 3 of your
//!           opponent's Digimon with digivolution cards less than or equal to this Digimon's
//!           digivolution cards can't attack or block until the end of your opponent's turn.
//! Special Play Condition: DigiXros -2: [Greymon] × [MailBirdramon]
//! Inherited: (none)
//! Security: (none)
//!
//! - DigiXros -2: two name slots [Greymon] × [MailBirdramon] (each max 1, §7-2 cost −2 per material).
//!
//! References: Q1949, Q1950.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_024::RESTRICT_PICK;
// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt10_024::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt10_024::MAT_SAVE_PROMPT;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }],
        move |ctx, _| {
            let mut ops = Vec::new();
            if ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
                let own = digivolution_card_count(ctx.game, me);
                // "3 of your opponent's Digimon with digivolution cards <= this Digimon's digivolution cards"
                // (Q1949: 0 ≤ N qualifies). `max_digivolution_cards(own)` caps the candidate dig-card count.
                let cap = own.min(u8::MAX as usize) as u8;
                let candidates =
                    ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(cap));
                if !candidates.is_empty() {
                    // "3 of your opponent's Digimon … can't attack or block" — mandatory-as-possible: pick
                    // exactly min(available, 3) (no "up to" / no decline; forced when ≤3 qualify).
                    let n = candidates.len().min(3) as u8;
                    let chosen = ctx.pick_digimons_prompt(
                        Filter::opponent_digimon().max_digivolution_cards(cap),
                        n,
                        n,
                        &RESTRICT_PICK,
                    )?;
                    let dur = until_their_turn_end(ctx);
                    {
                        let batch_targets = chosen;
                        ops.extend(
                            Simultaneous::Restrict {
                                targets: batch_targets.clone(),
                                restriction: Restriction::Attack,
                                duration: dur.clone(),
                            }
                            .into_ops(),
                        );
                        ops.extend(
                            Simultaneous::Restrict {
                                targets: batch_targets.clone(),
                                restriction: Restriction::Block,
                                duration: dur,
                            }
                            .into_ops(),
                        );
                    }
                }
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-024",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -2: [Greymon] × [MailBirdramon] — two named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メイルバードラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] This Digimon gains ＜Rush＞ for the turn. Then, if DigiXrosing, 3 of your opponent's Digimon with digivolution cards less than or equal to this Digimon's digivolution cards can't attack or block until the end of your opponent's turn.",
                "【登場時】このターンの間、このデジモンは≪速攻≫を得る。その後、デジクロスしていたとき、次の相手のターン終了まで、進化元の枚数がこのデジモンの進化元の枚数以下の相手のデジモン3体はアタックとブロックができない。",
                "【登場時】此回合內，此數碼寶貝獲得《速攻》。之後，進行數碼合體時，在下一個對方回合結束前，對方3隻進化元卡張數少於此數碼寶貝的進化元卡張數的數碼寶貝不能攻擊和格擋。",
                "【登场时】 本回合中，此数码宝贝获得《速攻》效果。此后，当进行了数码合体时，直到下个对方的回合结束为止，对方3只进化源张数不多于此数码宝贝进化源张数的数码宝贝无法进行攻击和阻挡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ2≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード2枚を自分のテイマー1体の下に置ける）",
                "《儲存資料2》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的2張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存2》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的2张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_2(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GRE",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MAILBIRD: CardDef = CardDef {
        number: "T-MB",
        name: "メイルバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BARE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBIG",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_U: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main]-activated card that deletes iid 1 — drives the real WouldBeDeletedSelf window.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DigiXros [Greymon] × [MailBirdramon] → cost 7 − 2×2 = 3; the [On Play] then grants ＜Rush＞ and
    // (DigiXrosing) restricts a bare opponent Digimon (0 ≤ this card's 2 dig cards).
    #[test]
    fn digixros_then_on_play_restricts_bare_opponent() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &OPP_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // MetalGreymon hand idx 0, Greymon hand idx 1, MailBirdramon on the field (iid 1).
        g.players[0].hand = vec!["BT10-024".into(), "T-GRE".into()];
        g.players[0].battle.push(inst(1, &["T-MB"]));
        g.players[1].battle.push(inst(10, &["T-OB"])); // bare opponent (0 dig cards)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(1),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The MetalGreymon (2 dig cards) gained ＜Rush＞.
        let mg_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-024"))
            .expect("MG on field")
            .iid;
        assert!(
            crate::has_keyword(c, &reg, mg_iid, Property::Rush),
            "gained ＜Rush＞"
        );
        // The bare opponent was restricted.
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "restricted attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "restricted block"
        );
    }

    // A bigger opponent (more dig cards than this MetalGreymon) is NOT a valid restriction target.
    #[test]
    fn digixros_does_not_restrict_bigger_opponent() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &OPP_BIG, &OPP_U]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-024".into(), "T-GRE".into()];
        g.players[0].battle.push(inst(1, &["T-MB"]));
        // Opponent with 3 dig cards (OppU×2 under OppBig) — more than MetalGreymon's 2.
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OU", "T-OU", "T-OBIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(1),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            e.decision().expect("d");
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "the bigger opponent is not restricted"
        );
    }

    // ＜Material Save 2＞: a would-be-deleted MetalGreymon saves its matching material under-cards under
    // a chosen Tamer; the deletion then proceeds (non-preventing).
    #[test]
    fn material_save_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // MetalGreymon (iid 1) over Greymon (material) over MailBirdramon (material).
        g.players[0]
            .battle
            .push(inst(1, &["T-GRE", "T-MB", "BT10-024"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Material Save: save both materials (mass pick), then the Tamer is the only one.
                DecisionKind::ChooseCards { options, .. } => {
                    let n = options.len();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..n).collect()),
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // MetalGreymon was deleted (non-preventing).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalGreymon deleted"
        );
        // Its two materials were saved under the Tamer.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-GRE"),
            "Greymon saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-MB"),
            "MailBirdramon saved under the Tamer"
        );
    }
}
