//! AD1-025 Omnimon.
//! digimon; red, white, blue; play cost 15; level 7; DP 15000.
//! Traits: Holy Warrior, Royal Knight, ADVENTURE, Hero.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! red/blue Lv.6: Cost 5.
//! Effect:
//! [Special Digivolution Condition] [DNA Digivolve] Lv.6 w/[Greymon] in name+Lv.6 w/[Garurumon] in name: Cost 0
//! ＜Raid＞＜Blocker＞＜Partition ([WarGreymon] & [MetalGarurumon])＞[On Play] [When Digivolving] Return all of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck. Then, delete 1 of your opponent's Digimon.[All Turns] [Once Per Turn] When any of your opponent's Digimon leave the battle area, trash 1 of their Option cards in the battle area and trash their top security card.
//! [Special Play Condition] Assembly -6: [WarGreymon]×[MetalGarurumon]
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ad1_025 as query;
use crate::cards::prelude::*;

/// The ＜Partition ([WarGreymon] & [MetalGarurumon])＞ spec-set — name-only slots (BT23-102 N4).
static PART_SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[],
        level: None,
        name: Some("ウォーグレイモン"),
    },
    PartitionSpec {
        colors: &[],
        level: None,
        name: Some("メタルガルルモン"),
    },
];

use crate::decision::prompt::catalog::ad1_025::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_025::OPTION_TRASH_PICK;

/// Assembly slot 1: the EXACT card name [WarGreymon] (§2-3-1-2 bare bracket, alias-aware).
fn slot_wargreymon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}
/// Assembly slot 2: the EXACT card name [MetalGarurumon] — NOT a name-contains.
fn slot_metalgarurumon(d: LiveCard<'_>) -> bool {
    query::PRINTED_2.matches(&d)
}

/// box1 `[On Play]`/`[When Digivolving]` (mandatory): return every opponent Digimon with as many
/// or fewer digivolution cards as this Digimon to the deck bottom; then delete 1 of the
/// opponent's Digimon (picked from the actual post-return board).
fn return_low_stacks_then_delete(ctx: &Ctx) -> RunResult {
    // "as many or fewer digivolution cards as this Digimon" — the §4-3-2 count (face-down
    // digivolution cards included), read at resolution time.
    let mine = ctx
        .self_iid
        .clone()
        .clone()
        .map_or(0, |me| digivolution_card_count(ctx.game, me));
    let opp_ids = ctx.all_digimons(Filter::opponent_digimon());
    let returned: Vec<Iid> = opp_ids
        .into_iter()
        .filter(|i| digivolution_card_count(ctx.game, i) <= mine)
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    // Mandatory batch return, no pick — descending board order.
    let mut batch_targets = Vec::new();
    for i in returned.iter().rev() {
        batch_targets.push(i.clone());
    }
    ops.extend(
        Simultaneous::ReturnToDeck {
            targets: batch_targets,
            top: false,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        return delete_after_returns(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_after_returns(ctx)
    }))
}

fn delete_after_returns(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// Q6117/Q6118: only an actual opponent Digimon departure triggers this effect.
fn opponent_digimon_left(ctx: &Ctx) -> RunResult {
    let Event::LeftBattle { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.facts
            .as_ref()
            .is_some_and(|f| f.owner != ctx.controller && f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "trash 1 of their Option cards in the battle area" — battle-area instances whose top is
    // an Option (ST20-14-style placements). Mandatory: pick when several, skip when none.
    let options: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
        .map(|i| i.iid())
        .collect();
    if !options.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(options, 1, 1, &OPTION_TRASH_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::TrashOptionInBattle { iid: t });
    }
    // "and trash their top security card" — mandatory; a no-op on an empty stack.
    ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-025",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in name: Cost 0 —
    // the colour-free Lv.6+Lv.6 line, name-keyed per side by the NEW-3 `dna_card_reqs` pair.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        cost: 0,
    }],
    // §2-3-1-3: name containment.
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("グレイモン")),
        Some(DnaCardReq::Contains("ガルルモン")),
    ]],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::ADVENTURE,
        crate::TypeTrait::HERO,
    ],
    // [Special Play Condition] Assembly -6: [WarGreymon]×[MetalGarurumon] (§7-3-1, two
    // exact-name slots).
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: slot_wargreymon,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: slot_metalgarurumon,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    properties: &[
        Property::Raid,
        Property::Blocker,
        Property::Partition { specs: &PART_SPECS },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return all of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck. Then, delete 1 of your opponent's Digimon.",
                "【登場時】【進化時】進化元枚数がこのデジモン以下の相手のデジモン全てをデッキの下に戻す。その後、相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】將對方全數進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。之後，消滅對方1隻數碼寶貝。",
                "【登场时】【进化时】将对方所有进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。此后，消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon leave the battle area, trash 1 of their Option cards in the battle area and trash their top security card.",
                "【お互いのターン】[ターンに1回]相手のデジモンがバトルエリアを離れたとき、バトルエリアの相手のオプションカード1枚を破棄し、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝離開戰鬥區時，廢除對方1張戰鬥區的行動卡、從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝离开战斗区时，丢弃对方战斗区中的1张选项卡牌，并丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| return_low_stacks_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_low_stacks_then_delete(ctx),
            },
        ),
        Effect::new(
            When::AnyLeftBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_digimon_left(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The two DNA / Assembly / Partition names.
    static WGREY6: CardDef = CardDef {
        number: "T-WGREY6",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static MGARU6: CardDef = CardDef {
        number: "T-MGARU6",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Assembly near-misses: a [Greymon]-CONTAINS name and the plain [Garurumon].
    static BLITZ: CardDef = CardDef {
        number: "T-BLITZ",
        name: "ブリッツグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Opponent fixtures.
    static VIC: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATK9: CardDef = CardDef {
        number: "T-ATK9",
        name: "Atkninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A battle-area Option instance (the box2 trash target).
    static OPTC: CardDef = CardDef {
        number: "T-OPTC",
        name: "Optioncard",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // An opponent Tamer (box2 must NOT fire on a Tamer deletion).
    static TMR: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamerperson",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.dp, 15000);
        assert_eq!(CARD.play_cost, 15);
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Blocker));
        // Two dual-colour OR-lines.
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Red]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Blue]);
        assert_eq!(CARD.digivolve[0].cost, 5);
        // The name-keyed DNA line: Lv.6+Lv.6 cost 0, index-aligned `dna_card_reqs`.
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].cost, 0);
        assert_eq!(CARD.dna[0].left.level, Some(6));
        assert_eq!(
            CARD.dna_card_reqs,
            &[[
                Some(DnaCardReq::Contains("グレイモン")),
                Some(DnaCardReq::Contains("ガルルモン")),
            ]]
        );
        // Assembly -6: two EXACT-name slots (a name-contains match must NOT fill them).
        let asm = CARD.assembly.as_ref().expect("Assembly -6");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots.len(), 2);
        assert!((slots[0].is)(LiveCard::loose(&WGREY6)));
        assert!(
            !(slots[0].is)(LiveCard::loose(&BLITZ)),
            "[WarGreymon] is the exact name — BlitzGreymon does not fill it"
        );
        assert!((slots[1].is)(LiveCard::loose(&MGARU6)));
        assert!(
            !(slots[1].is)(LiveCard::loose(&GARU)),
            "[MetalGarurumon] is the exact name — plain Garurumon does not fill it"
        );
        // ＜Partition ([WarGreymon] & [MetalGarurumon])＞ — name-only slots.
        let specs = CARD
            .properties
            .iter()
            .find_map(|p| match p {
                Property::Partition { specs } => Some(*specs),
                _ => None,
            })
            .expect("Partition icon");
        assert_eq!(specs[0].name, Some("ウォーグレイモン"));
        assert_eq!(specs[1].name, Some("メタルガルルモン"));
        assert_eq!(specs[0].level, None);
    }

    // NEW-3 `dna_card_reqs` through the real player-facing cost path: a [Greymon]+[Garurumon]
    // Lv.6 pair costs 0 in EITHER order; a Greymon+Greymon pair is REJECTED (revert the
    // `dna_card_reqs` field on this card → the last assert fails).
    #[test]
    fn dna_card_reqs_gate_greymon_plus_garurumon_only() {
        let reg = Registry::new(vec![&CARD, &WGREY6, &MGARU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-025".into()];
        g.players[0].battle.push(inst(1, &["T-WGREY6"]));
        g.players[0].battle.push(inst(2, &["T-MGARU6"]));
        g.players[0].battle.push(inst(3, &["T-WGREY6"]));
        let dna_pairs: Vec<[crate::Iid; 2]> = crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .into_iter()
            .filter_map(|a| match a {
                Action::DnaDigivolve {
                    hand_idx: 0,
                    sources,
                    ..
                } => Some(sources),
                _ => None,
            })
            .collect();
        assert!(
            dna_pairs.contains(&[1, 2]),
            "[Greymon] + [Garurumon] Lv.6s fill the named line, got {dna_pairs:?}"
        );
        assert!(
            dna_pairs.contains(&[2, 3]),
            "a reversed name assignment remains a legal material set"
        );
        assert_eq!(dna_pairs.len(), 2, "each material set appears only once");
        assert!(
            !dna_pairs.contains(&[1, 3]) && !dna_pairs.contains(&[3, 1]),
            "two [Greymon]s can't fill both name sides, got {dna_pairs:?}"
        );
    }

    // box1 (pure): own count 3 → the opponents with 3 and 2 digivolution cards are returned
    // (descending board order), the 5-card one is kept and is the ONLY delete candidate.
    #[test]
    fn box1_returns_low_stacks_then_deletes_from_the_rest() {
        let reg = Registry::new(vec![&CARD, &VIC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "AD1-025"])); // 3 dv cards
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-VIC"])); // 3 → returned
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-VIC"])); // 2 → returned
        g.players[1].battle.push(inst(
            12,
            &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-VIC"],
        )); // 5 → kept
        let answers = [Answer::Iids(vec![12])]; // the (forced) delete pick
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-025".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match return_low_stacks_then_delete(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::ReturnToDeck { targets, .. }) if targets.contains(&ctx.game.test_reference(10)))),
                    "the 3-dv opponent is returned (as many), got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::ReturnToDeck { targets, .. }) if targets.contains(&ctx.game.test_reference(11)))),
                    "the 2-dv opponent is returned (fewer), got {ops:?}"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::ReturnToDeck { targets, .. }) if targets.contains(&ctx.game.test_reference(12)))),
                    "the 5-dv opponent stays, got {ops:?}"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::Delete { .. })),
                    "no deletion is chosen before the returns apply, got {ops:?}"
                );
            }
            other => panic!("expected Then, got {other:?}"),
        }
    }

    // box1 (engine, played from hand — 0 digivolution cards): the bare opponent is returned to
    // the deck BOTTOM (`Vec` front), the stacked one is kept and deleted; the delete then fires
    // box2 (no battle Option → just the top security trash) — the full chain in one act.
    #[test]
    fn engine_play_returns_to_deck_bottom_deletes_and_chains_box2() {
        let reg = Registry::new(vec![&CARD, &VIC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["AD1-025".into()];
        g.players[1].battle.push(inst(10, &["T-VIC"])); // 0 dv → returned
        g.players[1].battle.push(inst(11, &["T-FILL", "T-VIC"])); // 1 dv → kept, deleted
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_delete_pick = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        label.as_ref(),
                        Some(DELETE_PICK.text()),
                        "the delete pick is labeled"
                    );
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the batch return completes before choosing deletion"
                    );
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_delete_pick, "the kept opponent is offered for deletion");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("AD1-025")),
            "Omnimon was played"
        );
        assert_eq!(c.memory, -5, "play cost 15 paid");
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-VIC"),
            "deck bottom = Vec front — the returned top landed there"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10)
                && !c.players[1].battle.iter().any(|i| i.iid == 11),
            "one returned, one deleted"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-VIC"),
            "the deleted Digimon is in the trash"
        );
        assert!(
            c.players[1].security.is_empty(),
            "box2 chained off box1's own RETURN leave (a non-deletion leave) and trashed \
             the top security card"
        );
    }

    // box1 [When Digivolving]: digivolving via the base Blue line also fires the shared handler
    // (box #1, not [On Play]'s #0).
    #[test]
    fn when_digivolving_returns_low_stacks_then_deletes() {
        static SRC6: CardDef = CardDef {
            number: "T-SRC6AD25",
            name: "T-SRC6AD25",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC6, &VIC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC6AD25"]));
        g.players[0].hand = vec!["AD1-025".into()];
        // The digivolved host now carries 1 digivolution card (the source), so the threshold is
        // 1: 0 and 1 dv-card opponents both return; a 2-dv-card one is kept, then deleted.
        g.players[1].battle.push(inst(10, &["T-VIC"])); // 0 dv → returned
        g.players[1].battle.push(inst(11, &["T-FILL", "T-VIC"])); // 1 dv → returned
        g.players[1]
            .battle
            .push(inst(12, &["T-FILL", "T-FILL", "T-VIC"])); // 2 dv → kept, deleted
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        while r == StepResult::AwaitDecision {
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { .. }) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![12]),
                    )
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-025"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10)
                && !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 0-dv and 1-dv opponents were both returned to the deck bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 2-dv opponent was kept, then deleted"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-VIC"));
    }

    #[test]
    fn box2_gates_on_opponent_digimon_leaves_only() {
        let reg = Registry::new(vec![&CARD, &VIC, &OPTC, &TMR]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-025"]));
        g.players[0].battle.push(inst(2, &["T-VIC"])); // own Digimon (the negative case)
        g.players[1]
            .battle
            .push(inst(20, &["T-OPTC"]).with_effect_placement());
        g.players[1].battle.push(inst(30, &["T-VIC"])); // the leaving opponent Digimon
        g.players[1].battle.push(inst(31, &["T-TMR"])); // an opponent Tamer (the negative case)
        let leaving = |iid: crate::Iid| crate::LiveEvent::LeftBattle {
            members: vec![crate::DepartureData {
                facts: crate::CardAtEvent::capture(&g, &reg, iid),
                iid,
                by_player: Some(0),
                battle: false,
                kind: LeaveKind::ReturnedToHandOrDeck,
            }],
        };
        let answers = [Answer::Iids(vec![20])]; // the (forced) Option pick
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-025".into()),
            0,
            leaving(30),
            When::AnyLeftBattle,
            None,
            None,
            None,
            &answers,
            0,
        );
        match opponent_digimon_left(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::TrashOptionInBattle {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(20)))),
                    "their battle-area Option is trashed, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
                    "and their top security card, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
        // The controller's own Digimon leaving is out of scope.
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-025".into()),
            0,
            leaving(2),
            When::AnyLeftBattle,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                opponent_digimon_left(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "your own Digimon leaving never fires the box"
        );
        // A leaving opponent TAMER is not "your opponent's Digimon".
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-025".into()),
            0,
            leaving(31),
            When::AnyLeftBattle,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                opponent_digimon_left(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a Tamer leaving never fires the box"
        );
    }

    // box2 (engine): a battle deletion of the opponent's Digimon trashes their picked battle
    // Option + their top security card; a SECOND deletion the same turn is silent (§15-14-1 OPT).
    #[test]
    fn engine_box2_fires_once_per_turn_on_opponent_battle_deletions() {
        let reg = Registry::new(vec![&CARD, &VIC, &ATK9, &OPTC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["AD1-025"])); // the listener (never attacks here)
        g.players[0].battle.push(inst(2, &["T-ATK9"]));
        g.players[0].battle.push(inst(3, &["T-ATK9"]));
        let mut v1 = inst(10, &["T-VIC"]);
        v1.suspended = true;
        g.players[1].battle.push(v1);
        let mut v2 = inst(11, &["T-VIC"]);
        v2.suspended = true;
        g.players[1].battle.push(v2);
        g.players[1]
            .battle
            .push(inst(20, &["T-OPTC"]).with_effect_placement());
        g.players[1]
            .battle
            .push(inst(21, &["T-OPTC"]).with_effect_placement());
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // First battle deletion → box2: the Option pick pauses, then both trashes apply.
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_option_pick = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(label.as_ref(), Some(OPTION_TRASH_PICK.text()));
                    saw_option_pick = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_option_pick, "two Options → a real labeled pick");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the picked Option was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OPTC"),
            "the Option is in their trash"
        );
        assert_eq!(c.players[1].security.len(), 1, "top security trashed");
        // Second deletion the SAME turn: the box is spent — no pick, no further trashes.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Digimon(11),
            }),
            StepResult::Idle,
            "[Once Per Turn]: the second leave is silent"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the second Option survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no second security trash this turn"
        );
    }

    // A p1 [Main] Option that deletes battle iid 1 — the opponent-effect deletion driver
    // (the ＜Partition＞ carve-out is "other than by your effects or a battle").
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // ＜Partition ([WarGreymon] & [MetalGarurumon])＞: deleting this Digimon (with both named
    // under-cards) by an OPPONENT effect offers the §16-29 play — both land for free.
    #[test]
    fn partition_plays_wargreymon_and_metalgarurumon_on_deletion() {
        let reg = Registry::new(vec![&CARD, &WGREY6, &MGARU6, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — p1 drives the deletion
        g.memory = -5;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-WGREY6", "T-MGARU6", "AD1-025"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // The only surfaced choice is p0's all-or-nothing <Partition> yes/no.
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Omnimon still leaves (§16-29 is non-preventing)"
        );
        let names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(|c| c.as_str()))
            .collect();
        assert_eq!(
            c.players[0].battle.len(),
            2,
            "both specified under-cards were played for free, got {names:?}"
        );
        assert!(names.contains(&"T-WGREY6") && names.contains(&"T-MGARU6"));
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PAD1025A1",
            name: "ウォーグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PAD1025A2",
            name: "ウォーグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PAD1025B",
            name: "メタルガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PAD1025F",
            name: "Partmon5F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PAD1025BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &["PAD1025F", "PAD1025A1", "PAD1025A2", "PAD1025B", "AD1-025"],
        ));
        g.players[1].battle.push(mk(20, &["PAD1025BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PAD1025A1".to_string())
                    && options.contains(&"PAD1025A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| card.as_str() == "PAD1025A1" || card.as_str() == "PAD1025A2")
                        .cloned()
                        .collect();
                    let chosen = options.iter().position(|card| card == "PAD1025A2").unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PAD1025A1".to_string(), "PAD1025A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1025A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1025A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1025B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
