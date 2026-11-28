//! EX4-020 MetalGreymon（メタルグレイモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Cyborg]/[Blue Flare]. Digivolve: Blue/Black 4 from Lv.4.
//! [Effect]
//!   [On Play] This Digimon gains ＜Rush＞ for the turn. If DigiXrosing, trash up to 2 digivolution
//!     cards of 1 of your opponent's Digimon.
//!   ＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this Digimon's
//!     DigiXros conditions from this Digimon's digivolution cards under 1 of your Tamers.)
//!   [Special Play Condition] DigiXros -2: Blue [Greymon] × [MailBirdramon]
//! [Inherited]
//!   [When Attacking] If this Digimon is [GreyKnightsmon], 1 of your opponent's Digimon with 3 or
//!     fewer digivolution cards can't attack until the end of your opponent's turn.
//! [Security] (none)
//! Q&A: Q3460 — the inherited "can't attack" is a snapshot on the chosen Digimon: it does NOT end if
//!   that Digimon's digivolution cards later increase to 4 or more.

use crate::card_query::catalog::ex4_020 as query;
use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::ex4_020::INH_RESTRICT;
use crate::decision::prompt::catalog::ex4_020::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::ex4_020::MAT_SAVE_PROMPT;
use crate::decision::prompt::catalog::ex4_020::TRASH_TARGET;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }],
        |ctx, _| {
            let mut ops = Vec::new();
            if ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
                // "trash up to 2 digivolution cards of 1 of your opponent's Digimon" — choose a target,
                // then which cards go (JA player-choice). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
                let cands: Vec<Iid> = ctx
                    .all_digimons(Filter::opponent_digimon())
                    .into_iter()
                    .collect();
                if !cands.is_empty()
                    && let Some(target) = ctx
                        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TARGET)?
                        .first()
                        .cloned()
                {
                    // "up to 2" — the engine asks for 0..=2, face-down cards included.
                    ops.push(Op::TrashChosenDigivolution {
                        iid: target,
                        count: Declared::UpTo(2),
                        digiburst: false,
                        selected: None,
                    });
                }
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// Inherited `[When Attacking]`: if the host is [GreyKnightsmon], 1 opponent Digimon with ≤3
/// digivolution cards can't attack until the opponent's turn ends.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_EXACT_1) {
        return Ok(Outcome::Nothing); // "If this Digimon is [GreyKnightsmon]"
    }
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(3),
        false,
        &INH_RESTRICT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid,
            restriction: Restriction::Attack,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-020",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -2: 青の「グレイモン」 × 「メイルバードラモン」 — the 「青の」 is the slot's own
    // `colors`.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                colors: &[Color::Blue],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] This Digimon gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.) If DigiXrosing, trash up to 2 digivolution cards of 1 of your opponent's Digimon.",
                "【登場時】このターンの間、このデジモンは≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。デジクロスしていたなら、相手のデジモン1体の進化元を、選んで2枚まで破棄する。",
                "【登場時】此回合內，此數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。若有進行數碼合體，選擇並廢除至多2張對方1隻數碼寶貝的進化元卡。",
                "【登场时】本回合中，此数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。若进行了数码合体，则选择并丢弃对方1只数码宝贝的最多2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon is [GreyKnightsmon], 1 of your opponent's Digimon with 3 or fewer digivolution cards can't attack until the end of your opponent's turn.",
                "【アタック時】このデジモンが「グレイナイツモン」なら、進化元が3枚以下の相手のデジモン1体は次の相手のターン終了までアタックできない。",
                "【攻擊時】若此數碼寶貝是「暴龍騎士獸」，在下一個對方回合結束前，對方1隻進化元卡在3張以下的數碼寶貝無法攻擊。",
                "【攻击时】若此数码宝贝为“灰骑士兽”，则对方1只进化源不多于3张的数码宝贝直到下个对方的回合结束为止无法攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞ (When this Digimon would be deleted, you may place 2 cards in this Digimon's DigiXros conditions from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ2≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード2枚を自分のテイマー1体の下に置ける）",
                "《儲存資料2》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的2張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存2》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的2张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MAILBIRD: CardDef = CardDef {
        number: "T-MAIL",
        name: "メイルバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GK: CardDef = CardDef {
        number: "T-GK",
        name: "グレイナイツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The printed 「青の」 qualifier on the [Greymon] slot — a RED Greymon is NOT a legal material
    // (empty the slot's `colors` → the red one matches and the DigiXros goes through → this
    // fails).
    #[test]
    fn digixros_blue_qualifier_rejects_red_greymon() {
        static RED_GREY: CardDef = CardDef {
            number: "T-RGREY",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&GREYMON)),
            "a BLUE Greymon fills the slot"
        );
        assert!(
            !CARD.digixros[0].materials[0].test_matches(&LiveCard::loose(&RED_GREY)),
            "a RED Greymon does NOT fill the Blue [Greymon] slot"
        );
        // Engine-level: the DigiXros action with the red Greymon as a material is illegal (no-op).
        let reg = Registry::new(vec![&CARD, &RED_GREY, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RGREY"], false));
        g.players[0].battle.push(inst(2, &["T-MAIL"], false));
        g.players[0].hand = vec!["EX4-020".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-020".to_string()),
            "the DigiXros with a red Greymon material was rejected (still in hand, r={r:?})"
        );
    }

    // The printed "Blue" qualifier asks what the material IS RIGHT NOW. A RED [Greymon]
    // standing on the field that an effect also made blue is a blue Digimon (Q1728: "the Digimon is
    // now treated as having two colors"), so it fills the Blue [Greymon] slot and the DigiXros goes
    // through — the same board that `digixros_blue_qualifier_rejects_red_greymon` refuses without
    // the grant.
    //
    // Revert proof: make the battle material's live view its print in
    // `Reader::xros_materials_accepted` (`sim/xros_link.rs`, the `XrosMaterial::Battle` arm) —
    //   `XrosMaterial::Battle(_) => self.registry.get(&candidate.display).map(crate::LiveCard::loose),`
    // — and this test goes red (the granted blue is invisible, the slot refuses the red Greymon and
    // the card stays in hand).
    #[test]
    fn digixros_blue_qualifier_accepts_a_greymon_an_effect_made_blue() {
        static RED_GREY: CardDef = CardDef {
            number: "T-RGREY20",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_GREY, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut grey = inst(1, &["T-RGREY20"], false);
        grey.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(grey);
        g.players[0].battle.push(inst(2, &["T-MAIL"], false));
        g.players[0].hand = vec!["EX4-020".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-020".to_string()),
            "the DigiXros was legal — the recoloured Greymon filled the Blue [Greymon] slot"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-020")),
            "MetalGreymon is on the field"
        );
    }

    // Stage B (Q7, user ruling 2026-08-25): a §7-2 slot's NAME criterion also asks what
    // the material IS RIGHT NOW. Both directions, on one board each.
    //
    // Revert proof (both tests, isolated to the NAME half): in `Reader::xros_materials_accepted`
    // (`sim/xros_link.rs`, the `XrosMaterial::Battle` arm) give the battle material a carrier whose
    // NAME is its print while its COLOURS still fold the board —
    //   `self.registry.get(&candidate.display).map(|def| crate::LiveCard::as_if_top(self.game, self.registry, *iid, def))`
    // in place of `crate::FieldCard::in_battle(self.game, self.registry, *iid)`. The renamed-INTO
    // test below goes red and the stage-A colour tests stay green, so the two halves are proved
    // separately. The renamed-AWAY direction is held one step earlier, by the live match in
    // `enumerate_xros_candidates` (same file): swap its `LiveCard::in_battle` for the printed
    // `self.registry.get(top).map(crate::LiveCard::loose)` and that test goes red.
    #[test]
    fn a_greymon_renamed_away_stops_filling_the_greymon_slot() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut grey = inst(1, &["T-GREY"], false); // a BLUE Greymon — legal without the rename
        grey.buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some("スカモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(grey);
        g.players[0].battle.push(inst(2, &["T-MAIL"], false));
        g.players[0].hand = vec!["EX4-020".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX4-020".to_string()),
            "a [Greymon] the board renamed to [Sukamon] no longer fills the slot (r={r:?})"
        );
    }

    #[test]
    fn a_digimon_renamed_to_greymon_starts_filling_the_greymon_slot() {
        static BLUE_NOBODY: CardDef = CardDef {
            number: "T-NOBODY20",
            name: "Nobodymon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_NOBODY, &MAILBIRD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        let mut nobody = inst(1, &["T-NOBODY20"], false);
        nobody.buffs_mut().push(Buff::rule(
            BuffKind::OverrideCardInfo {
                name: Some("グレイモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(nobody);
        g.players[0].battle.push(inst(2, &["T-MAIL"], false));
        g.players[0].hand = vec!["EX4-020".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-020")),
            "a Digimon the board renamed to [Greymon] fills the slot"
        );
    }

    // DigiXros -2 [Greymon] × [MailBirdramon]: plays MetalGreymon for cost 5 (7 − 2), grants ＜Rush＞,
    // and (DigiXrosing) trashes 2 of an opponent Digimon's digivolution cards.
    #[test]
    fn digixros_play_grants_rush_and_trashes_opponent_unders() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &SRC4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // The two DigiXros materials in the battle area (Greymon + MailBirdramon).
        g.players[0].battle.push(inst(1, &["T-GREY"], false));
        g.players[0].battle.push(inst(2, &["T-MAIL"], false));
        g.players[0].hand = vec!["EX4-020".into()];
        // An opponent Digimon with 2 digivolution cards (T-OPP over two T-OPP).
        g.players[1]
            .battle
            .push(inst(3, &["T-OPP", "T-OPP", "T-SRC4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])), // trash target
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // 2 unders
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let mg = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX4-020"));
        let mg = mg.expect("MetalGreymon on the field");
        assert!(
            crate::has_keyword(c, &reg, mg.iid, Property::Rush),
            "gained ＜Rush＞"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("opp survives");
        assert_eq!(
            opp.stack().len(),
            1,
            "both opponent digivolution cards trashed"
        );
    }

    // ＜Material Save 2＞: when MetalGreymon (DigiXrosed over Greymon+MailBirdramon) would be deleted,
    // the matching under-cards are saved under a Tamer; the deletion still happens.
    #[test]
    fn material_save_saves_material_under_cards_on_deletion() {
        static TAMER: CardDef = CardDef {
            number: "T-TM",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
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
        let reg = Registry::new(vec![&CARD, &GREYMON, &MAILBIRD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts (deletes)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1's side (their turn)
        g.next_iid = 30;
        // MetalGreymon over its two DigiXros materials + a Tamer to save under.
        g.players[0]
            .battle
            .push(inst(1, &["T-GREY", "T-MAIL", "EX4-020"], false));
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
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1])) // delete MetalGreymon
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                } // save both
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                } // the Tamer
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
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "MetalGreymon deleted (non-preventing)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-GREY"),
            "[Greymon] saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-MAIL"),
            "[MailBirdramon] saved under the Tamer"
        );
    }

    // Inherited [When Attacking] under GreyKnightsmon: an opponent Digimon with ≤3 dv cards can't attack.
    #[test]
    fn inherited_restricts_when_host_is_greyknightsmon() {
        let reg = Registry::new(vec![&CARD, &GK, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // GreyKnightsmon carrying MetalGreymon as a digivolution card → the inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["EX4-020", "T-GK"], false));
        g.players[1].battle.push(inst(2, &["T-OPP"], true)); // the attack target (deleted in battle)
        g.players[1].battle.push(inst(3, &["T-OPP"], false)); // a bystander with ≤3 dv cards (restrict target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // restrict the bystander (survives to be checked)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the opponent Digimon can't attack (host is GreyKnightsmon)"
        );
    }
}
