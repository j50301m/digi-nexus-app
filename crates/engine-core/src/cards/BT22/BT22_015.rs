//! BT22-015 Omnimon（オメガモン） — Digimon / Red·White·Blue / Lv.7 / DP 15000 / play 15 / Mega / Vaccine /
//!   [Holy Warrior][Royal Knight][CS].
//! Digivolve: Red Lv.6: Cost 6 / Blue Lv.6: Cost 6 (the frame "Red/Blue Lv.6" = an OR — two
//!   single-colour lines, NOT a §4-24 AND; BT5-086 Omnimon convention).
//!   [Special Digivolution Condition] [Digivolve] Lv.6 w/[CS] trait: Cost 5.
//!   [DNA Digivolve] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in name: Cost 0.
//! [Effect]
//!   ＜Blocker＞ ＜Decode (Red/Black Lv.3)＞ ＜Decode (Blue/Yellow Lv.3)＞
//!   [On Play] [When Attacking] Delete 1 of your opponent's Digimon with the lowest DP.
//!   [When Digivolving] For every 2 same-level cards this Digimon's stack has, return 1 of your
//!     opponent's Digimon to the bottom of the deck. Then, this Digimon may attack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4870, Q4871, Q4930, Q6768, Q6808, §11, §2-3-1-3, §2-5.

use crate::cards::prelude::*;

static DEC_RB3: DecodeSpec = DecodeSpec {
    colors: &[Color::Red, Color::Black],
    level: Some(3),
    ..DecodeSpec::EMPTY
};
static DEC_BY3: DecodeSpec = DecodeSpec {
    colors: &[Color::Blue, Color::Yellow],
    level: Some(3),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt22_015::DELETE_PICK;
use crate::decision::prompt::catalog::bt22_015::RETURN_PICK;

/// `[On Play]/[When Attacking]`: delete 1 opponent Digimon with the lowest EFFECTIVE DP (§2-5).
fn delete_lowest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    // A single lowest is taken automatically; only a DP tie is a real choice.
    if let [only] = cands.as_slice() {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]));
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[When Digivolving]`: for every 2 same-level cards in this Digimon's stack, return 1 opponent
/// Digimon to the deck bottom; then this Digimon may attack.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Snapshot the stack's levels (owned) BEFORE any pausing pick (§ read-before-effect).
    // "ALL stacked cards, the active top included" is Q4930 / Q6808, verbatim: "2 or more cards
    // with the same level AMONG ALL OF THE STACKED CARDS"; Q6768 rules the same, worded its own
    // way ("... are found when looking at all of the stacked cards"), so it is cited beside them
    // rather than inside their quotation marks — this comment is the one that fixed a Q being
    // made to say something it does not, so it does not get to do it either.
    // Q4871 (this card) rules only the ARITHMETIC below — its example's top is a level the pair
    // count never touches, so it cannot say whether the top counts. Read as the top's PRINTED
    // level (see `printed_level`).
    let levels: Vec<CardNumber<u8>> = inst
        .under_cards(ctx.registry)
        .map(|(_, d)| d.printed_level())
        .chain(top_card_def(ctx.game, ctx.registry, &me).map(|d| d.printed_level()))
        .collect();
    // pairs = Σ floor(count_of_level / 2) over each DISTINCT level (Q4871).
    let mut pairs = 0usize;
    let mut seen: Vec<CardNumber<u8>> = Vec::new();
    for &lv in &levels {
        if seen.contains(&lv) {
            continue;
        }
        seen.push(lv);
        pairs += levels.iter().filter(|&&x| x == lv).count() / 2;
    }

    let mut ops: Vec<Op> = Vec::new();
    let mut returned: Vec<Iid> = Vec::new();
    let mut batch_targets = Vec::new();
    for _ in 0..pairs {
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| !returned.contains(iid))
            .collect();
        if cands.is_empty() {
            break;
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
        else {
            break;
        };
        returned.push(target.clone());
        batch_targets.push(target);
    }
    ops.extend(
        Simultaneous::ReturnToDeck {
            targets: batch_targets,
            top: false,
        }
        .into_ops(),
    );
    // "Then, this Digimon may attack." (BT15-015 model — the op offers the decline).
    ops.push(Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-015",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[CS] trait: Cost 5.
        DigivolveReq {
            level: Some(6),
            cost: 5,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in name: Cost 0 — the printed
    // sides carry NO colour; the names ride the index-aligned `dna_card_reqs` pair (§2-3-1-3
    // contains,).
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
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("グレイモン")),
        Some(DnaCardReq::Contains("ガルルモン")),
    ]],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[
        Property::Blocker,
        Property::Decode { spec: &DEC_RB3 },
        Property::Decode { spec: &DEC_BY3 },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Delete 1 of your opponent's Digimon with the lowest DP.",
                "【登場時】【アタック時】最もDPの低い相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】消滅對方1隻DP值最低的數碼寶貝。",
                "【登场时】【攻击时】消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] For every 2 same-level cards this Digimon's stack has, return 1 of your opponent's Digimon to the bottom of the deck. Then, this Digimon may attack.",
                "【進化時】このデジモンに重ねられているLv.の同じカード2枚ごとに、相手のデジモン1体をデッキの下に戻す。その後、このデジモンでアタックできる。",
                "【進化時】每有2張疊放在此數碼寶貝、相同Lv.的卡片，將對方1隻的數碼寶貝放回卡組下面。之後，可以使用此數碼寶貝進行攻擊。",
                "【进化时】此数码宝贝中每重叠有2张Lv.数值相同的卡牌，将对方的1只数码宝贝放回到其卡组最下方。此后，可以用此数码宝贝进行攻击。",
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
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS6: CardDef = CardDef {
        number: "T-CS6",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "L3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "L4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_two_decodes_blocker_and_lines() {
        assert_eq!(
            CARD.properties
                .iter()
                .filter(|p| matches!(p, Property::Decode { .. }))
                .count(),
            2,
            "two independent ＜Decode＞ (Q4870)"
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        // OR digivolve: Red Lv.6 and Blue Lv.6, plus the [CS] Lv.6 special line.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 5)
        );
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].cost, 0);
    }

    // Regression: the DNA sides are NAME-keyed ("w/[Greymon] in name" + "w/[Garurumon]
    // in name"), not colour-keyed — a red+blue Lv.6 pair with the wrong names is rejected (the
    // old approximation accepted it), a BLACK [Greymon]-name Lv.6 is accepted (colour dropped),
    // and the pair works in EITHER §8-2-2 order. Revert `dna_card_reqs` to `&[]` (and the sides to
    // Red/Blue) → the wrong-name pair fuses / the black Greymon is rejected → this fails.
    #[test]
    fn dna_requires_greymon_and_garurumon_names_not_colours() {
        static RED6: CardDef = CardDef {
            number: "T-R6",
            name: "Red6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BLUE6: CardDef = CardDef {
            number: "T-B6",
            name: "Blue6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BLK_WARGREY: CardDef = CardDef {
            number: "T-BWG",
            name: "ブラックウォーグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static MGARU: CardDef = CardDef {
            number: "T-MGA",
            name: "メタルガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE6, &BLK_WARGREY, &MGARU]);
        // Negative: red Lv.6 + blue Lv.6 with the wrong names (the OLD colour approximation's
        // accepted shape) is rejected.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R6"], false));
        g.players[0].battle.push(inst(2, &["T-B6"], false));
        g.players[0].hand = vec!["BT22-015".into()];
        g.players[0].deck = vec!["T-R6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // Drain to Idle so a WRONGLY-accepted fusion cannot hide behind this card's own
        // unconditional "may attack" ChooseMode (`committed()` on a stalled run is the
        // pre-action state — a vacuous pass).
        let mut guard0 = 0;
        while r == StepResult::AwaitDecision && guard0 < 25 {
            guard0 += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT22-015".to_string()),
            "a wrong-named red+blue Lv.6 pair no longer satisfies the named line"
        );
        // Positive + §8-2-2 either-order: a BLACK BlackWarGreymon ([Greymon] in name — the
        // printed side has no colour) + MetalGarurumon, listed Garurumon-side FIRST.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 8;
        g2.memory = 5;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["T-MGA"], false));
        g2.players[0].battle.push(inst(2, &["T-BWG"], false));
        g2.players[0].hand = vec!["BT22-015".into()];
        g2.players[0].deck = vec!["T-R6".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. } => e2.answer_choice(Answer::Number(0)), // decline "may attack"
                _ => e2.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r2, StepResult::Idle, "the DNA digivolve fully resolved");
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-015")),
            "a black [Greymon]-name Lv.6 + [Garurumon]-name Lv.6 fuses in the swapped order"
        );
    }

    // [On Play] (effect index 0): a single lowest-DP opponent is deleted automatically.
    #[test]
    fn on_play_deletes_the_lowest_dp_foe() {
        let reg = Registry::new(vec![&CARD, &OPP, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-015".into()];
        g.players[1].battle.push(inst(10, &["T-L4"], false)); // 4000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // 5000
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // [When Attacking] (effect index 1): attacking deletes the lowest-DP opponent Digimon too.
    #[test]
    fn when_attacking_deletes_the_lowest_dp_foe() {
        let reg = Registry::new(vec![&CARD, &OPP, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-015"], false));
        g.players[1].battle.push(inst(10, &["T-L4"], false)); // 4000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // 5000
        g.players[1].security = vec!["T-OPP".into()]; // avoid an immediate 0-security game end
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // Q4871: 2 Lv.3 + 2 Lv.4 in the stack (+ Lv.6 source + Lv.7 Omnimon) → pairs = 2 → 2 opponents
    // returned to the deck bottom.
    #[test]
    fn digivolving_returns_one_per_level_pair() {
        let reg = Registry::new(vec![&CARD, &CS6, &L3, &L4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        // A [CS] Lv.6 source with 2 Lv.3 + 2 Lv.4 under it (satisfies the [CS] Lv.6 line, cost 5).
        g.players[0]
            .battle
            .push(inst(1, &["T-L3", "T-L3", "T-L4", "T-L4", "T-CS6"], false));
        g.players[0].hand = vec!["BT22-015".into()];
        g.players[0].deck = vec!["T-L3".into(), "T-L3".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Return whichever opponent Digimon is offered.
                    let pick = options
                        .into_iter()
                        .find(|&x| x == 10 || x == 11)
                        .unwrap_or(0);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![pick]),
                    )
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)), // decline the "may attack"
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            0,
            "both opponents returned to deck bottom (pairs = 2)"
        );
    }
}
