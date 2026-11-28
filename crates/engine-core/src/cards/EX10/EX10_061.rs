//! EX10-061 Apocalymon（アポカリモン） — Digimon / White / Lv.7 / DP 16000 / play cost 17 / Mega / Unknown attribute /
//!   [Unidentified].
//! Digivolve: (none printed standard line — the printed digivolve field is empty).
//!   [Special Digivolution Condition] [Digivolve] Lv.6 w/[Dark Masters] trait: Cost 5.
//! [Effect]
//!   When this card would be played, by placing 1 of each face-up [Dark Masters] trait card with
//!     different names from your security stack under this card, reduce the play cost by 4 for each
//!     card placed.
//!   [On Play] [When Digivolving] You may play 1 of each [Dark Masters] trait card with different
//!     names from this Digimon's digivolution cards without paying the costs. Then, all of your
//!     [Dark Masters] trait Digimon gain ＜Rush＞ for the turn. At turn end, delete the Digimon this
//!     effect played.
//! [Inherited] (none)   [Security] (none)
//! Q&A:
//!   Q5783/Q5784 — you MUST place ALL differently-named face-up [Dark Masters] cards from security
//!     when possible (can't cherry-pick a subset); OR place none (decline the whole reduction).
//!   Q5785/Q5786 — same "all differently-named or none" rule for the [On Play] play-from-dv.
//!   Q5741/Q5742 — the played Digimon are deleted at the end-of-turn deletion timing (immediate
//!     handover); a simultaneous [End of Your Turn] effect is the turn player's chosen order.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_061::GROUP_DARK_MASTERS;

use crate::decision::prompt::catalog::ex10_061::UNDER_PICK;

use crate::decision::prompt::catalog::ex10_061::SECURITY_PICK;

use crate::decision::prompt::catalog::ex10_061::WOULD_PLAY_GATE;
fn is_dark_masters(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_061::TRAIT_EXACT_1.matches(&d)
}

static WOULD_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&WOULD_PLAY_GATE),
    payment: CostPlan::One(CostPart::StageDistinctFaceUpSecurity {
        accept: |d| is_dark_masters(&d),
        prompt: &SECURITY_PICK,
        group: &GROUP_DARK_MASTERS,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReducePlayCost(4 * input.paid().map_or(0, |paid| paid.applied().count(0)) as i32)
    }),
});

/// `[On Play]`/`[When Digivolving]` shared body.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut candidates: Vec<(usize, CardId)> = Vec::new();
    if let Some((pl, ix)) = crate::find_instance(ctx.game, &me)
        && let Some(inst) = ctx.game.battle(pl).nth(ix)
    {
        for (slot, source_id, def) in inst.under_cards_with_ids(ctx.registry) {
            if is_dark_masters(&def) {
                candidates.push((slot, source_id.into()));
            }
        }
    }
    let mut plays: Vec<Op> = Vec::new();
    // "you may" — a single yes/no gate over the WHOLE set (Q5786: all-or-nothing, or none).
    if !candidates.is_empty() {
        let selected = ctx.choose_under_cards_one_each_name_or_none_prompt(
            &me,
            |d| is_dark_masters(&d),
            &GROUP_DARK_MASTERS,
            &UNDER_PICK,
        )?;
        plays = Simultaneous::PlayWithoutPaying {
            sources: selected
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
    }
    if plays.is_empty() {
        return rush_for_dark_masters(ctx, Vec::new());
    }
    Ok(Outcome::then_sequence(plays, |ctx, applied| {
        // (c) "At turn end, delete the Digimon this effect played" (Q5741 — immediate handover) —
        // the instances the plays of step 1 reported.
        let newcomers: Vec<Op> = applied
            .played()
            .into_iter()
            .map(|iid| Op::DeleteAtEndOfTurn {
                iid,
                duration: EndOfTurnDuration::EveryTurn,
            })
            .collect();
        rush_for_dark_masters(ctx, newcomers)
    }))
}

/// (b) "Then, all of your [Dark Masters] trait Digimon gain ＜Rush＞ for the turn" — the pool is
/// read on the board the plays left (§15-8-3-7), so the ones this effect just played are in it.
fn rush_for_dark_masters(ctx: &Ctx, mut ops: Vec<Op>) -> RunResult {
    ops.push(Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::Rush),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: Some("ダークマスターズ".into()),
        effect: None,
        side: AuraSide::Own,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-061",
    name: "アポカリモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(17),
    // No printed standard digivolve line; only the [Special Digivolution Condition].
    digivolve: &[DigivolveReq {
        level: Some(6),
        cost: 5,
        traits: &["ダークマスターズ"],
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 of each [Dark Masters] trait card with different names from this Digimon's digivolution cards without paying the costs. Then, all of your [Dark Masters] trait Digimon gain ＜Rush＞ for the turn. At turn end, delete the Digimon this effect played.",
                "【登場時】【進化時】このデジモンの進化元から、名称の異なる特徴に「ダークマスターズ」を持つカード1枚ずつをコストを支払わずに登場できる。その後、ターン終了まで、特徴に「ダークマスターズ」を持つ自分のデジモン全ては≪速攻≫を得る。ターン終了時、この効果で登場したデジモンを消滅させる。",
                "【登場時】【進化時】從此數碼寶貝的進化元中，名稱不同擁有「黑暗四天王」特徵的卡片各1張不需耗費消耗值即可登場。之後，在回合結束前，我方擁有「黑暗四天王」特徵的數碼寶貝全體獲得《速攻》。回合結束時，消滅以此效果登場的數碼寶貝。",
                "【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用登场名称不同且拥有“黑暗四天王”特征的卡牌各1张。此后，直到回合结束为止，我方所有拥有“黑暗四天王”特征的数码宝贝获得《速攻》效果。当回合结束时，消灭通过此效果登场的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by placing 1 of each face-up [Dark Masters] trait card with different names from your security stack under this card, reduce the play cost by 4 for each card placed.",
                "このカードが登場するとき、自分のセキュリティから、名称の異なる特徴に「ダークマスターズ」を持つ表向きのカード1枚ずつをこのカードの下に置くことで、置いたカード1枚ごとに、支払う登場コスト-4。",
                "這張卡片登場時，從我方安全區中，將名稱不同擁有「黑暗四天王」特徵正面朝上的卡片各1張放置在這張卡片下面，每有1張以此放置的卡片，耗費登場消耗值-4。",
                "当此卡牌将要登场时，可从我方的安防区中，将名称不同且拥有“黑暗四天王”特征的正面朝上卡牌各1张置于此卡牌最下方，且每放置1张卡牌，需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Two DIFFERENTLY-named [Dark Masters] Digimon (for the distinct-name enumeration).
    static DM_A: CardDef = CardDef {
        number: "T-DMA",
        name: "メタルシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    static DM_B: CardDef = CardDef {
        number: "T-DMB",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A THIRD, differently-named [Dark Masters] Digimon — kept OFF the staged/played pool so the
    // "pre-existing [Dark Masters] Digimon gains ＜Rush＞" clause has an unambiguous target (distinct
    // from the freshly-played DM_A/DM_B instances).
    static DM_C: CardDef = CardDef {
        number: "T-DMC",
        name: "ピエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Dark Masters] digivolve source (for the [When Digivolving] engine test — matches the
    // printed SDC line).
    static SRC_DM6: CardDef = CardDef {
        number: "T-DM6",
        name: "Dm6mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.dp, 16000);
        assert_eq!(CARD.colors, &[Color::White]);
        assert_eq!(CARD.attribute.as_trait(), ["不明"]);
        assert_eq!(CARD.digivolve.len(), 1, "only the [Dark Masters] SDC line");
        assert_eq!(CARD.digivolve[0].traits, &["ダークマスターズ"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"種族不明")
        );
    }

    // Engine-driven end-to-end: WouldBePlayed stages the 2 distinct FACE-UP [Dark Masters] security
    // cards under Apocalymon (one copy per name; face-down excluded) at −4 cost each, THEN its own [On Play]
    // plays both of those just-staged cards back out for free (each gains ＜Rush＞), grants ＜Rush＞ to
    // a pre-existing [Dark Masters] Digimon, and schedules the two played Digimon for EOT deletion.
    #[test]
    fn play_from_hand_engine_stages_security_then_plays_dv_and_grants_rush() {
        let reg = Registry::new(vec![&CARD, &DM_A, &DM_B, &DM_C]);
        let mut g = base_game();
        g.memory = 10; // the clamp ceiling — still above the reduced cost (17 - 8 = 9)
        g.players[0].hand = vec!["EX10-061".into()];
        g.players[0].security = vec![
            SecCard::up(("T-DMA".to_string()).into()),
            SecCard::up(("T-DMB".to_string()).into()),
            SecCard::up(("T-DMA".to_string()).into()), // duplicate name — either physical copy may be selected
            SecCard::down(("T-DMB".to_string()).into()), // face-DOWN — excluded
        ];
        // A pre-existing [Dark Masters] Digimon on the field (a DIFFERENT name from DM_A/DM_B, so it
        // can't be confused with the freshly-played instances below).
        g.players[0].battle.push(inst(2, &["T-DMC"]));
        g.ensure_card_ids();
        let unselected_copy = g.players[0].security[0].clone();
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![2, 1])))), // choose the second physical copy of DM_A
                Answer::Indices(vec![0, 1]), // Play both distinct digivolution cards.
            ],
        );
        let c = e.committed();
        // The unselected duplicate and face-down card stay in security.
        assert_eq!(c.players[0].security[0], unselected_copy);
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the duplicate and the face-down security card were not staged, got {:?}",
            c.players[0].security
        );
        assert_eq!(
            c.memory,
            10 - 9,
            "the reduced play cost (17 - 8 = 9) was paid"
        );
        let apocalymon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-061"))
            .expect("Apocalymon is on the field");
        assert_eq!(
            apocalymon.stack().len(),
            1,
            "both staged dv cards were played back out by [On Play], got {:?}",
            apocalymon.stack()
        );
        let dma = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DMA"))
            .expect("MetalSeadramon was played as a free Digimon");
        let dmb = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DMB"))
            .expect("Puppetmon was played as a free Digimon");
        assert!(
            crate::has_keyword(c, &reg, dma.iid, Property::Rush)
                && crate::has_keyword(c, &reg, dmb.iid, Property::Rush),
            "both freshly-played [Dark Masters] Digimon gained ＜Rush＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the pre-existing [Dark Masters] Digimon (iid 2) also gained ＜Rush＞"
        );
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == dma.iid)
                && c.pending_eot_deletes.iter().any(|d| d.iid == dmb.iid),
            "both played Digimon are scheduled for end-of-turn deletion, got {:?}",
            c.pending_eot_deletes
        );
    }

    // "1 of each FACE-UP [Dark Masters] card from your security stack" — a face-DOWN one is not a
    // candidate, so with no face-up [Dark Masters] the whole replacement never engages: no gate is
    // asked and the full 17 cost is paid. Only the face-up flag differs from the passing sibling
    // above (same card, same security slot), so this isolates that one clause.
    // Reading face-down security here would incorrectly offer the activation gate.
    #[test]
    fn would_be_played_without_faceup_dark_masters() {
        let reg = Registry::new(vec![&CARD, &DM_A]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-061".into()];
        g.players[0].security = vec![SecCard::down(("T-DMA".to_string()).into())]; // face-DOWN only
        g.players[1].deck = vec!["T-DMA".into(); 4]; // paying 17 flips the turn; p1 draws
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the face-down [Dark Masters] card was never a candidate to place"
        );
        let apocalymon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-061"))
            .expect("Apocalymon is on the field");
        assert_eq!(
            apocalymon.stack(),
            vec!["EX10-061".to_string()],
            "nothing was placed underneath, got {:?}",
            apocalymon.stack()
        );
        assert_eq!(
            c.memory,
            10 - 17,
            "no reduction applied — the full printed cost was paid"
        );
    }

    // Blocked step 1: the §15-1-3 turn flag stops the play-from-under, so the [Dark
    // Masters] card stays as a digivolution card and nothing enters. "The Digimon this effect
    // played" is then nobody (the play reports no instance), so no end-of-turn deletion is
    // scheduled — the old sequential `next_iid + k` guess queued one anyway.
    #[test]
    fn a_blocked_play_from_under_schedules_no_deletion() {
        let reg = Registry::new(vec![&CARD, &SRC_DM6]);
        let mut g = base_game();
        g.memory = 10;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].hand = vec!["EX10-061".into()];
        g.players[0].battle.push(inst(1, &["T-DM6"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec!["T-DM6".to_string(), "EX10-061".to_string()],
            "the play lock held: the [Dark Masters] card stayed a digivolution card, got {:?}",
            host.stack()
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing entered, so nothing is scheduled for deletion: {:?}",
            c.pending_eot_deletes
        );
    }

    // [When Digivolving] engine-driven: the same shared `on_play_when_dig` body, reached via a real
    // digivolve onto a Lv.6 [Dark Masters] source (the printed SDC line) — WouldBePlayed never polls
    // a digivolve, so only the single [On Play]-shared gate is asked.
    #[test]
    fn when_digivolving_engine_plays_buried_dark_masters_source() {
        let reg = Registry::new(vec![&CARD, &SRC_DM6]);
        let mut g = base_game();
        g.memory = 10; // the clamp ceiling — above the SDC digivolve cost (5)
        g.players[0].hand = vec!["EX10-061".into()];
        g.players[0].battle.push(inst(1, &["T-DM6"])); // Lv.6 [Dark Masters] source
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])], // play the buried [Dark Masters] source for free
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            host.stack(),
            vec!["EX10-061".to_string()],
            "the buried [Dark Masters] source was played back out, got {:?}",
            host.stack()
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DM6"))
            .expect("the source was played as a fresh Digimon");
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "the played [Dark Masters] Digimon gained ＜Rush＞"
        );
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "it is scheduled for end-of-turn deletion, got {:?}",
            c.pending_eot_deletes
        );
    }

    // 完全同一名称 (PDF-02): the [Appmon] and non-[Appmon] 「ハックモン」 are DIFFERENT names, so
    // both face-up security cards are staged and the cost drops by 4 twice. Keying the set by
    // `def.name` stages one and reduces by 4 once.
    #[test]
    fn two_families_of_one_collision_name_are_two_security_candidates() {
        static HUCK_PLAIN: CardDef = CardDef {
            number: "T-HKP",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::DARK_MASTERS],
            ..CardDef::EMPTY
        };
        static HUCK_APPMON: CardDef = CardDef {
            number: "T-HKA",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::DARK_MASTERS, crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HUCK_PLAIN, &HUCK_APPMON]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-061".into()];
        g.players[0].security = vec![
            SecCard::up(("T-HKP".to_string()).into()),
            SecCard::up(("T-HKA".to_string()).into()),
        ];
        g.players[1].deck = vec!["T-HKP".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
                Answer::Indices(vec![0, 1]), // Play both staged digivolution cards.
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "both face-up [Dark Masters] cards were candidates, got {:?}",
            c.players[0].security
        );
        assert_eq!(
            c.memory,
            10 - (17 - 8),
            "2 distinct names → −4 twice; one name would leave 17 − 4"
        );
    }

    #[test]
    fn security_materials_choose_physical_versions_and_order_together() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("BT15-031").unwrap(),
            crate::cards::card("EX10-012").unwrap(),
            crate::cards::card("EX10-020").unwrap(),
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![
            SecCard::up("BT15-031".into()),
            SecCard::up("EX10-012".into()),
            SecCard::up("EX10-020".into()),
            SecCard::down("EX10-012".into()),
        ];
        g.ensure_card_ids();
        let original = g.players[0].security.clone();
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));

        let DecisionKind::ChooseGrouped {
            options, groups, ..
        } = e.decision().unwrap().kind.selection_kind()
        else {
            panic!("choose a physical copy of each available name");
        };
        assert_eq!(options, &["BT15-031", "EX10-012", "EX10-020"]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].eligible, vec![0, 1]);
        assert!(groups.iter().all(|group| group.min == 1 && group.max == 1));
        assert_eq!(e.game().players[0].security, original);
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![2, 1])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseGrouped {
                allow_none: true,
                ..
            }
        ));
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "one card of each name reduces the cost by eight"
        );
        assert_eq!(
            c.players[0].security,
            vec![original[0].clone(), original[3].clone()]
        );
        let apocalymon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            .unwrap();
        assert_eq!(
            apocalymon.stack(),
            vec!["EX10-012", "EX10-020", CARD.number]
        );
    }

    #[test]
    fn digivolution_materials_choose_second_same_name_version_to_play() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("BT15-031").unwrap(),
            crate::cards::card("EX10-012").unwrap(),
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        // Materials previously placed under MetalSeadramon include a face-down card.
        // Its top satisfies Apocalymon's printed Lv.6 [Dark Masters] digivolution condition.
        g.players[0].battle.push(
            inst(1, &["BT15-031", "EX10-012"]).with_facedown_digivolution(vec!["BT15-031".into()]),
        );
        let mut e = Engine::new(g, &reg);
        let mut saw_copies = false;
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![1])],
            |decision| {
                if let DecisionKind::ChooseGrouped {
                    options, groups, ..
                } = &decision.kind
                {
                    saw_copies = true;
                    assert_eq!(
                        options,
                        &["BT15-031", "EX10-012"],
                        "face-down material is excluded"
                    );
                    assert_eq!(groups.len(), 1);
                    assert_eq!(groups[0].eligible, vec![0, 1]);
                }
            },
        );
        assert!(saw_copies);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(host.stack(), vec!["BT15-031", "BT15-031", CARD.number]);
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-012"))
            .expect("the selected second version was played");
        assert!(crate::has_keyword(c, &reg, played.iid, Property::Rush));
        assert!(c.pending_eot_deletes.iter().any(|d| d.iid == played.iid));
        assert_eq!(c.memory, 5);
    }

    #[test]
    fn staging_security_materials_triggers_dynasmon_recovery_after_whole_batch() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("EX10-012").unwrap(),
            crate::cards::card("EX10-020").unwrap(),
            crate::cards::card("BT6-044").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &["BT6-044"]));
        g.players[0].deck = vec!["ST1-02".into()];
        g.players[0].security = vec![
            SecCard::up("EX10-012".into()),
            SecCard::up("EX10-020".into()),
            SecCard::down("ST1-02".into()),
            SecCard::down("ST1-02".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut result = e.act(action);
        let mut gates = 0;
        let mut ordered = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    allow_none: true, ..
                } => Answer::Indices(vec![]),
                DecisionKind::ChooseGrouped { .. } => {
                    assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1]);
                    assert_eq!(e.game().players[0].security.len(), 4);
                    ordered = true;
                    gates += 1;
                    Answer::Indices(vec![0, 1])
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    Answer::Bool(gates == 1) // stage security, then keep the materials underneath
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            result = e.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert!(ordered);
        assert_eq!(gates, 1);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "four minus two materials, then Recovery +1"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "Dynasmon recovered the deck card"
        );
        let apocalymon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            .unwrap();
        assert_eq!(apocalymon.stack().len(), 3);
        assert_eq!(c.memory, 1);
    }
}
