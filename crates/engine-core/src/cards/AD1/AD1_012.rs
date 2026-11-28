//! AD1-012 CresGarurumon.
//! digimon; blue, black; play cost 12; level 6; DP 12000.
//! Traits: Beast Knight, ADVENTURE.
//! Form: Mega. Attribute: Data.
//! Digivolve:
//! blue/black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name or w/[ADVENTURE] trait: Cost 3
//! ＜Alliance＞ ＜Evade＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's lowest level Digimon to the hand. Then, this Digimon and 1 of your Digimon with [Greymon] in its name may unsuspend.[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then, you may change the attack target to 1 of your Digimon.
//! [Special Play Condition] Assembly -4: [WereGarurumon: Sagittarius Mode]×[Garurumon]
//! Inherited:
//! [Your Turn] This Digimon's attack target can't change.
//! Security:
//! None.

use crate::card_query::catalog::ad1_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_012::RETARGET_PICK;

use crate::decision::prompt::catalog::ad1_012::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::ad1_012::GREYMON_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::ad1_012::RETURN_PICK;
use crate::decision::prompt::catalog::ad1_012::SELF_UNSUSPEND_GATE;
/// Assembly slot 1: the EXACT card name [WereGarurumon: Sagittarius Mode] (§2-3-1-2 bare bracket).
fn slot_weregarurumon_sagittarius(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}
/// Assembly slot 2: the EXACT card name [Garurumon] — NOT a name-contains (WereGarurumon etc.
/// don't fill it).
fn slot_garurumon(d: LiveCard<'_>) -> bool {
    query::PRINTED_2.matches(&d)
}

/// box1 (`[On Play]`/`[When Digivolving]`/`[When Attacking]`, one OPT key): you may return 1 of
/// the opponent's lowest-level Digimon to the hand; then this Digimon and 1 of your
/// [Greymon]-named Digimon may unsuspend (each half runs regardless of the return — Then =
/// sequencing).
fn bounce_lowest_then_unsuspend(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "You may return 1 of your opponent's lowest level Digimon to the hand." — a labeled
    // yes/no gate, then the mandatory tie pick (printed top level, the EX12-034 convention).
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so it
    // neither sets nor ties the extreme — the old `map_or(0, ..)` made every level-less opponent
    // the unique "lowest level" Digimon.
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if min.exists() {
        {
            let tied: Vec<Iid> = ids.into_iter().filter(|i| ctx.level(i) == min).collect();
            if let Some(t) = ctx
                .pick_from_iids_prompt(tied, 0, 1, &RETURN_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::ReturnToHand { iid: t });
            }
        }
    }
    if ops.is_empty() {
        return unsuspend_after_bounce(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        unsuspend_after_bounce(ctx)
    }))
}

fn unsuspend_after_bounce(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // §1-3-3: each requested state permits an already-active recipient.
    if let Some(me) = ctx.self_iid.clone()
        && ctx.pick_yesno_prompt(&SELF_UNSUSPEND_GATE)?
    {
        ops.push(Op::Unsuspend { iid: me });
    }
    let greys =
        ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GREYMON));
    if !greys.is_empty()
        && let Some(grey) = ctx
            .pick_from_iids_prompt(greys, 0, 1, &GREYMON_UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Unsuspend { iid: grey });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// A hand card named "Omnimon Alter-S" (alias-aware) that has a `DnaReq` (the DNA target).
fn is_omnimon_alter_s(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_EXACT_2.matches(&d)
}

/// Whether the pair `(a, b)` satisfies one of `into`'s printed `[DNA Digivolve]` lines, in
/// either ordering — printed colours/levels (the EX12-017 pre-check shape; the executor
/// re-validates with the full effective view).
fn dna_pair_ok(into: LiveCard<'_>, a: &impl CardFacts, b: &impl CardFacts) -> bool {
    fn side(spec: &DnaSourceSpec, d: &impl CardFacts) -> bool {
        spec.color.is_none_or(|c| d.has_color(c)) && spec.level.is_none_or(|l| d.is_level(l))
    }
    into.dna()
        .iter()
        .any(|r| (side(&r.left, a) && side(&r.right, b)) || (side(&r.left, b) && side(&r.right, a)))
}

/// The battle-area live top of `iid` (the EX12-017 helper).
fn top_def<'g>(ctx: &'g Ctx, iid: Iid) -> Option<FieldCard<'g>> {
    top_card_def(ctx.game, ctx.registry, iid)
}

/// box2 `[Opponent's Turn][OPT]` when an opponent's Digimon attacks: optional DNA into the
/// hand's [Omnimon Alter-S], then an independent retarget (Q6080), including when the DNA
/// half is declined/unavailable — the standalone attack retarget (the EX12-017 Q6746 twin).
fn opp_attack_dna_or_retarget(ctx: &Ctx) -> RunResult {
    // "[Opponent's Turn]": honor the printed bracket explicitly (the ST14-09 discipline) — the
    // `WhenOpponentAttacks` broadcast already only reaches the non-attacking side today.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, card)| ctx.registry.get(card).is_some_and(is_omnimon_alter_s))
        .map(|(index, card)| (index, card.clone()))
        .collect();
    let valid = |target: usize, a: &DnaSourceCand, b: &DnaSourceCand| {
        let (DnaSourceCand::Field(a), DnaSourceCand::Field(b)) = (a, b) else {
            return false;
        };
        candidates
            .get(target)
            .and_then(|(_, card)| ctx.registry.get(card))
            .zip(top_def(ctx, a.clone()).zip(top_def(ctx, b.clone())))
            .is_some_and(|(into, (left, right))| dna_pair_ok(into, &left, &right))
    };
    if let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: candidates.clone(),
        },
        DnaSourceSlots::optional_pool(yours),
        Some(&valid),
        &DNA_SET_PROMPT,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            |ctx, _| retarget_after_dna(ctx),
        ));
    }
    retarget_after_dna(ctx)
}

fn retarget_after_dna(ctx: &Ctx) -> RunResult {
    // "Then, you may change the attack target to 1 of your Digimon." — stands alone when the
    // DNA half is declined or unavailable (Then = sequencing, the EX12-017 Q6746 twin).
    if ctx.game.current_attack().is_some() {
        let targets = ctx.all_digimons(Filter::your_digimon());
        if !targets.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(targets, 0, 1, &RETARGET_PICK)?
                .first()
                .cloned()
        {
            return Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: AttackTarget::Digimon(t),
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "AD1-012",
    name: "クーレスガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Garurumon] in name: Cost 3 (name-contains, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[ADVENTURE] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST_KNIGHT, crate::TypeTrait::ADVENTURE],
    // [Special Play Condition] Assembly -4: [WereGarurumon: Sagittarius Mode]×[Garurumon]
    // (§7-3-1, two exact-name slots).
    assembly: Some(AssemblyReq {
        discount: 4,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: slot_weregarurumon_sagittarius,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: slot_garurumon,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    properties: &[Property::Alliance, Property::Evade],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's lowest level Digimon to the hand. Then, this Digimon and 1 of your Digimon with [Greymon] in its name may unsuspend.",
                "【登場時】【進化時】【アタック時】[ターンに1回]最もLv.の低い相手のデジモン1体を手札に戻せる。その後、このデジモンと名称に「グレイモン」を含む自分のデジモン1体をアクティブにできる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］可將對方1隻Lv.最低的數碼寶貝放回手牌。之後，此數碼寶貝和我方1隻名稱包含「暴龍獸」的數碼寶貝可置為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以将对方1只Lv.数值最低的数码宝贝放回到其手牌中。此后，可以将此数码宝贝和我方1只名称中包含“暴龙兽”的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then, you may change the attack target to 1 of your Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分のデジモン2体で手札の「オメガモン Alter-S」にジョグレス進化できる。その後、アタックの対象を自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸 Alter-S」。之後，可將攻擊對象變更為我方1隻數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将我方2只数码宝贝合步进化成手牌中的“奥米加兽 Alter-S”。此后，可以将攻击对象变更为我方的1只数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| bounce_lowest_then_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_attack_dna_or_retarget(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Opponent fixtures: a Lv.5 and two tied Lv.3s (the lowest).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Greymon]-named ally (the unsuspend half's pick).
    static GREY: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // The two DNA materials (blue Lv.6 + red Lv.6) and the DNA-capable [Omnimon Alter-S].
    static SRC_BLUE: CardDef = CardDef {
        number: "T-SRCB",
        name: "Srcbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC_RED: CardDef = CardDef {
        number: "T-SRCR",
        name: "Srcredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン Alter-S",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A small ally (the opponent's declared attack target).
    static SM: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The opponent attacker (5000 DP — loses any retargeted battle here).
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The inherited-box host + an opposing Blocker.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // The two exact-name Assembly materials + a near-miss name.
    static WGSM: CardDef = CardDef {
        number: "T-WGSM",
        name: "ワーガルルモン：サジタリウスモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
    static METALGARU: CardDef = CardDef {
        number: "T-MGARU",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert_eq!(CARD.play_cost, 12);
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Evade));
        // Two OR-lines (Blue, Black) + a name-contains SDC line + an [ADVENTURE]-trait SDC line.
        assert_eq!(CARD.digivolve.len(), 4);
        assert_eq!(CARD.digivolve[2].name, Some("ガルルモン"));
        assert_eq!(CARD.digivolve[3].traits, &["アドベンチャー"]);
        // Assembly -4: two EXACT-name slots (a name-contains match must NOT fill them).
        let asm = CARD.assembly.as_ref().expect("Assembly -4");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 4);
        assert_eq!(slots.len(), 2);
        assert!((slots[0].is)(LiveCard::loose(&WGSM)));
        assert!(
            !(slots[0].is)(LiveCard::loose(&GARU)),
            "slot 1 wants the Sagittarius Mode"
        );
        assert!((slots[1].is)(LiveCard::loose(&GARU)));
        assert!(
            !(slots[1].is)(LiveCard::loose(&METALGARU)),
            "[Garurumon] is the exact name — MetalGarurumon does not fill it"
        );
    }

    // box1: return one of the TIED lowest-level opponents to the hand (the Lv.5 is not a legal
    // pick), then unsuspend self and the (auto-taken single) suspended [Greymon]-named ally.
    // box1, run through the ENGINE (the tests below call the pure handler directly, which never
    // reaches the box-coverage trace): [On Play] returns the lowest-level opponent to the hand.
    #[test]
    fn box1_engine_on_play_returns_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-012".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].battle.push(inst(11, &["T-OPP3"])); // the sole lowest level
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),     // the return gate
                Answer::Iids(vec![11]), // the lowest-level tie pick
                Answer::Bool(false),    // decline the active-self unsuspend
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-level opponent left the battle area"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPP3".to_string()),
            "returned to the opponent's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the higher-level opponent was not targeted"
        );
    }

    #[test]
    fn box1_returns_lowest_level_and_unsuspends_self_and_greymon() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP3, &GREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        let mut me = inst(1, &["AD1-012"]);
        me.suspended = true; // the [When Attacking] state — the self-unsuspend half is live
        g.players[0].battle.push(me);
        let mut grey = inst(2, &["T-MGREY"]);
        grey.suspended = true;
        g.players[0].battle.push(grey);
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].battle.push(inst(11, &["T-OPP3"]));
        g.players[1].battle.push(inst(12, &["T-OPP3"])); // ties with 11 → a real pick
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.players[0].battle[0].suspended = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_unsuspend = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SELF_UNSUSPEND_GATE)
            {
                assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
                saw_unsuspend = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SELF_UNSUSPEND_GATE)
                    {
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
                        saw_unsuspend = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&RETURN_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&GREYMON_UNSUSPEND_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_unsuspend);
        for iid in [1, 2] {
            assert!(
                !e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .suspended
            );
        }
    }

    // box1 "Then" is sequencing: declining the return still offers the unsuspend halves; and the
    // lowest-level gate never targets a non-minimum level.
    #[test]
    fn box1_unsuspend_runs_even_when_return_declined() {
        let reg = Registry::new(vec![&CARD, &OPP5, &GREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-012"])); // already active; its optional processing is declined
        let mut grey = inst(2, &["T-MGREY"]);
        grey.suspended = true;
        g.players[0].battle.push(grey);
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let answers = [
            Answer::Iids(vec![]),  // decline the return
            Answer::Bool(false),   // decline the legal active-self processing
            Answer::Iids(vec![2]), // pure Ctx picks pause even with one candidate
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-012".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenPlayedDigivolvingOrAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        match bounce_lowest_then_unsuspend(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::ReturnToHand { .. })),
                    "the return was declined"
                );
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Unsuspend {
                            iid: expected_instance_0
                        } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                    "the unsuspend half still runs (Then = sequencing), got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box2 (pure): on the opponent's turn, when their Digimon attacks, the DNA op carries the
    // independent retarget continuation (Q6080: before the result's pending triggers).
    #[test]
    fn box2_dna_has_independent_retarget_continuation() {
        let reg = Registry::new(vec![&CARD, &SRC_BLUE, &SRC_RED, &OMNI, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-012"]));
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCR"]));
        g.players[0].hand = vec!["T-OMNI".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let answers = [
            // The one DNA window: options [T-OMNI, AD1-012, T-SRCB, T-SRCR] — target + the
            // blue/red Lv.6 pair (AD1-012 itself is also a legal blue Lv.6).
            Answer::Indices(vec![0, 2, 3]),
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-012".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 10,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &answers,
            0,
        );
        match opp_attack_dna_or_retarget(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::DnaDigivolve {
                        hand_idx: 0,
                        sources: [expected_instance_0, expected_instance_1],
                        then: None,
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)) && expected_instance_1.eq(&ctx.game.test_reference(3)))),
                "the DNA op is followed by an independent continuation, got {ops:?}"
            ),
            other => panic!("expected Then, got {other:?}"),
        }
    }

    // box2 (engine): the opponent attacks → DNA the two Lv.6s into [Omnimon Alter-S] → the continuation
    // re-aims the attack onto the 15000-DP result; the original target lives, the attacker dies.
    #[test]
    fn box2_engine_dna_then_retargets_onto_the_result() {
        let reg = Registry::new(vec![&CARD, &SRC_BLUE, &SRC_RED, &OMNI, &SM, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["AD1-012"])); // the box2 holder
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCR"]));
        let mut sus = inst(4, &["T-SM"]);
        sus.suspended = true;
        g.players[0].battle.push(sus); // the declared target
        g.players[0].hand = vec!["T-OMNI".into()];
        g.players[0].deck = vec!["T-SM".into(); 4]; // the §8-2-3 DNA draw
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the DNA gate pauses");
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // The one DNA window: options [T-OMNI, AD1-012, T-SRCB, T-SRCR] — pick target + 2/3.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 2, 3])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // The independent pick includes the actual DNA result iid 100.
        let mut r = e.answer_choice(Answer::Iids(vec![100]));
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 4),
            "the original target survived (the attack was re-aimed)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2)
                && !c.players[0].battle.iter().any(|i| i.iid == 3),
            "both DNA sources were consumed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 100),
            "the DNA result is on the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the battle against the 15000-DP DNA result"
        );
    }

    // box2 (engine, the Q6746 twin): with no DNA candidates at all, the box still offers the
    // standalone retarget — CresGarurumon takes the hit and wins the battle.
    #[test]
    fn box2_engine_retarget_works_without_dna() {
        let reg = Registry::new(vec![&CARD, &SM, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["AD1-012"])); // 12000 DP
        let mut sus = inst(4, &["T-SM"]);
        sus.suspended = true;
        g.players[0].battle.push(sus);
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        // No DNA candidates → the first decision is the RETARGET gate.
        assert_eq!(r, StepResult::AwaitDecision, "the retarget gate pauses");
        let mut r = e.answer_choice(Answer::Iids(vec![1])); // re-aim onto CresGarurumon itself
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 4),
            "the original target survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the re-aimed battle against 12000 DP"
        );
    }

    // Inherited [Your Turn]: a CONTINUOUS persistent, live only on the controller's
    // turn. Q6081 is this card's own ruling — the lock also refuses a switch by its OWN side.
    #[test]
    fn inherited_lock_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-012", "T-HOST"]));
        g.turn = 0; // your turn → the lock is live
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn]: the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → off
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "the [Your Turn] lock is off on the opponent's turn"
        );
    }

    // Inherited (engine): a buried AD1-012 suppresses the opposing ＜Blocker＞ offer — the attack
    // resolves against the declared target in one step (a block is a §12-1-1 target switch).
    #[test]
    fn inherited_engine_blocker_cannot_switch_the_target() {
        let reg = Registry::new(vec![&CARD, &HOST, &SM, &BLK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-012", "T-HOST"])); // the 15000-DP carrier
        let mut sus = inst(10, &["T-SM"]);
        sus.suspended = true;
        g.players[1].battle.push(sus); // the declared target
        g.players[1].battle.push(inst(11, &["T-BLK"])); // an unsuspended ＜Blocker＞
        let mut e = Engine::new(g, &reg);
        // With the no-switch mark the block offer is suppressed → no pause at all.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "no block offer — the inherited lock suppresses the switch"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the declared target was deleted in battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Blocker never entered the battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived"
        );
    }
    #[test]
    fn failed_dna_still_offers_independent_retarget() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &OMNI, &SM, &ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["AD1-012"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"]));
        for body in &mut g.players[0].battle {
            body.buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Digivolve),
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[0].hand = vec!["T-OMNI".into()];
        g.players[0].security = vec!["T-SM".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(RETARGET_PICK.text())
        );
        assert_eq!(e.game().players[0].hand, vec!["T-OMNI".to_string()]);
        let mut r = e.answer_choice(Answer::Iids(vec![1]));
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.committed().players[0].hand, vec!["T-OMNI".to_string()]);
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_active_self_and_greymon_remain_independent_opt_choices()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept_self, choose_grey) in [
            (false, true, true),
            (true, true, true),
            (false, false, false),
            (false, true, false),
        ] {
            // Trusted snapshot: Zudomon is blue Lv.5; Greymon supplies the printed name recipient.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &["ST2-09"], rested),
                state_instance(2, &["ST1-07"], rested),
                state_instance(3, &["ST1-07"], true),
                state_instance(4, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(&mut engine, &registry, Ok(action)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine
                    .decision()
                    .ok_or("self choice")?
                    .prompt
                    .label
                    .as_ref(),
                Some(&*SELF_UNSUSPEND_GATE)
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Bool(accept_self))?,
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("Greymon choice")?;
            assert_eq!(d.prompt.label.as_ref(), Some(&*GREYMON_UNSUSPEND_PICK));
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("Greymon selection".into());
            };
            assert_eq!(options, &vec![2, 3]);
            assert_eq!((*min, *max), (0, 1));
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(if choose_grey { vec![2] } else { vec![] })
                )?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 6);
            for (iid, suspended) in [
                (1, rested && !accept_self),
                (2, rested && !choose_grey),
                (3, true),
                (4, true),
            ] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(suspended)
                );
            }
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                u8::from(accept_self || choose_grey)
            );
        }
        Ok(())
    }
}
