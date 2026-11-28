//! EX12-032 WereGarurumon（ワーガルルモン） — Digimon / Blue·Purple / Lv.5 / DP 7000 / play 7 / Ultimate /
//!   Vaccine / [Beastkin]/[NSo]/[VB].
//! Digivolve (standard): Blue·Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Garurumon] in name or w/[NSo]/[VB] trait: Cost 3
//!   [DNA Digivolve] Blue/yellow Lv.4 + purple/red Lv.4: Cost 0
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until
//!     their turn ends.
//!   [When Attacking] If this Digimon's stack has 2 or more same-level cards, it may digivolve
//!     into a Digimon card with [Garurumon] in its name or the [NSo] or [VB] trait in the trash
//!     with the cost reduced by 2.
//! [Inherited]
//!   ＜Decode (Lv.4 or lower w/[Gabumon]/[Garurumon] in name or w/[NSo]/[VB] trait)＞ (When this
//!     Digimon would leave the battle area other than in battle, you may play 1 specified Digimon
//!     card from its digivolution cards without paying the cost.)
//! [Security] (none)
//!
//! References: Q6768, Q6769, §15-1-3, §8-1-2.

use crate::card_query::catalog::ex12_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_032::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex12_032::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex12_032::RESTRICT_PICK;

/// The trash-digivolve / SDC name-trait spec: [Garurumon] in name or the [NSo]/[VB] trait.
fn garurumon_nso_vb(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARURUMON.matches(&d)
        || (crate::card_query::catalog::ex12_032::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_032::TRAIT_EXACT_2.matches(&d))
}

/// Inherited ＜Decode＞ spec pred: [Gabumon]/[Garurumon] in name or the [NSo]/[VB] trait
/// (the Lv.≤4 cap lives on the spec's fixed fields).
fn gabu_garu_nso_vb(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
        || query::NAME_CONTAINS_GARURUMON.matches(&d)
        || (crate::card_query::catalog::ex12_032::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_032::TRAIT_EXACT_2.matches(&d))
}

static DEC: DecodeSpec = DecodeSpec {
    level: Some(4),
    level_or_lower: true,
    is: Some(gabu_garu_nso_vb),
    ..DecodeSpec::EMPTY
};

/// The opponent's battle-area Digimon-or-Tamer instances (the OR target set the AND-only
/// `Filter` can't express — the ST22-09 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// box1 `[On Play]`/`[When Digivolving]`: 1 opponent Digimon-or-Tamer can't suspend until
/// their turn ends (mandatory pick; an empty opposing board fizzles).
fn cant_suspend_one(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

/// box2 `[When Attacking]`: if the stack has 2+ same-level cards (Q6768), may digivolve into a
/// matching Digimon card in the trash with the cost reduced by 2.
fn attacking_trash_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !stack_has_same_level_pair(ctx.game, ctx.registry, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Trash DIGIMON cards matching the spec that this Digimon can reach.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Trash,
            &crate::effect_evolution::catalog::ex12_032::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.printed_card_type() == CardType::Digimon && garurumon_nso_vb(d),
        )
        .into_iter()
        .filter_map(|i| ctx.game.trash(p).get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((trash_index, _)) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: p,
            target: me,
            trash_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex12_032::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-032",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::NSO,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Garurumon] in name or w/[NSo]/[VB]: Cost 3
        // (one line per alternative; `name` = name-CONTAINS).
        DigivolveReq {
            name: Some("ガルルモン"),
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["NSo"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["VB"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/yellow Lv.4 + purple/red Lv.4: Cost 0 — a `DnaSourceSpec.color` is a
    // single colour, so the colour-set pair {B,Y}×{P,R} is enumerated as 4 left×right combos
    // (the engine ORs across the slice and tries both orderings per req — the EX9-045 idiom).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    inherited_decode: &[&DEC],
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon's stack has 2 or more same-level cards, it may digivolve into a Digimon card with [Garurumon] in its name or the [NSo] or [VB] trait in the trash with the cost reduced by 2.",
                "【アタック時】このデジモンにLv.の同じカードが2枚以上重ねられているなら、このデジモンをトラッシュの名称に「ガルルモン」を含むか特徴「NSo」/「VB」を持つデジモンカードに支払うコスト-2で進化できる。",
                "【攻擊時】若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，此數碼寶貝可以耗費消耗值-2進化成廢卡區中名稱包含「加魯魯獸」或擁有「NSo」/「VB」特徵的數碼寶貝卡。",
                "【攻击时】若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则可以将此数码宝贝以需支付的费用-2进化成废弃区中的名称中包含“加鲁鲁兽”或拥有“NSo”/“VB”特征的数码宝贝卡牌。",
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
                run: |ctx| cant_suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| cant_suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| attacking_trash_digivolve(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static SMALL: CardDef = CardDef {
        number: "T-SMALL32",
        name: "T-SMALL32",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-BLUE5",
        name: "T-BLUE5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-BLUE4",
        name: "T-BLUE4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The trash target: name contains "Garurumon", printed line Blue Lv.5: Cost 4 → pays 4−2=2.
    static MEGA_GARU: CardDef = CardDef {
        number: "T-MGARU",
        name: "Megaガルルモン Test",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM32",
        name: "T-OTAM32",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SMALL, &BLUE5, &BLUE4, &MEGA_GARU, &OPP_TAMER])
    }

    #[test]
    fn on_play_restricts_suspend_on_digimon_or_tamer() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-032".into()];
        g.players[1].battle.push(inst(10, &["T-OTAM32"]));
        g.players[1].battle.push(inst(11, &["T-SMALL32"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the mandatory D-or-T pick pauses"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the TAMER carries the can't-suspend restriction"
        );
        assert_eq!(c.memory, 8 - 7, "hard play paid 7");
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card restricts an opponent Digimon/Tamer's suspend.
    #[test]
    fn when_digivolving_restricts_suspend_on_digimon_or_tamer() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BLUE4"])); // Blue Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-032".into()];
        g.players[1].battle.push(inst(10, &["T-OTAM32"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the mandatory D-or-T pick pauses"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))),
            "the TAMER carries the can't-suspend restriction"
        );
    }

    // Q6768: a Lv.5 top over a Lv.5 digivolution card qualifies — the mid-attack trash digivolve
    // pays the cheapest accepting line − 2, and the attack continues with the new top (§8-1-2).
    #[test]
    fn attacking_with_same_level_pair_digivolves_from_trash_discounted() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-BLUE5", "EX12-032"]));
        g.players[0].deck = vec!["T-SMALL32".into(); 2]; // the §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-MGARU".into()];
        let mut victim = inst(10, &["T-SMALL32"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the digivolve gate pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0])); // the single trash candidate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3 - 2, "line cost 4 − 2 = 2 paid");
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(|s| s.as_str()),
            Some("T-MGARU"),
            "digivolved into the trash card mid-attack"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attack continued: the 12000-DP new top won the battle"
        );
    }

    // A 5/4/3 ladder has NO same-level pair — the box never opens (no pause, plain attack).
    #[test]
    fn attacking_without_same_level_pair_never_offers() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-SMALL32", "T-BLUE4", "EX12-032"]));
        g.players[0].trash = vec!["T-MGARU".into()];
        let mut victim = inst(10, &["T-SMALL32"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "no pair → no gate (Q6768)"
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(|s| s.as_str()),
            Some("EX12-032"),
            "no digivolve happened"
        );
    }

    #[test]
    fn static_shape_lines_dna_and_decode_spec() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "two §4-24 colour lines + three SDC alternative lines"
        );
        assert_eq!(CARD.dna.len(), 4, "the {{B,Y}}×{{P,R}} colour-set combos");
        assert!(
            CARD.dna
                .iter()
                .all(|d| d.cost == 0 && d.left.level == Some(4) && d.right.level == Some(4))
        );
        assert_eq!(CARD.inherited_decode.len(), 1);
        // The NEW-8 pred: name-contains + trait alternatives under the Lv.≤4 cap.
        static GABU3: CardDef = CardDef {
            number: "T-G3",
            name: "ガブモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static NSO4: CardDef = CardDef {
            number: "T-N4",
            name: "T-N4",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::NSO],
            ..CardDef::EMPTY
        };
        static GARU6: CardDef = CardDef {
            number: "T-G6",
            name: "Megaガルルモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        assert!(DEC.matches(&GABU3), "Lv.3 [Gabumon] name qualifies");
        assert!(DEC.matches(&NSO4), "Lv.4 [NSo] trait qualifies");
        assert!(!DEC.matches(&GARU6), "Lv.6 fails the Lv.≤4 cap (Q6769)");
    }
}
