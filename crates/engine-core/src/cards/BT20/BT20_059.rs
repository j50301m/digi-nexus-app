//! BT20-059 Gankoomon (X Antibody)（ガンクゥモンX抗体） — Digimon / Black / Lv.6 / DP 13000 / play 13 / Mega / Data /
//!   [Holy Warrior]·[X Antibody]·[Royal Knight].
//! Digivolve: Black·Red Lv.5: Cost 5 (an OR — a black OR a red Lv.5 source, §4-24) /
//!   [Special Digivolution Condition] [Digivolve] [Gankoomon]: Cost 2.
//! [Effect]
//!   [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if [Gankoomon] or
//!     [X Antibody] is in this Digimon's digivolution cards, until the end of your opponent's turn, none
//!     of your Digimon are affected by your opponent's Digimon's effects.
//!   [Opponent's Turn] All of your Digimon with [Sistermon] or [Huckmon] in their names or the
//!     [Royal Knight] trait gain ＜Reboot＞ and ＜Blocker＞.
//! [Inherited]
//!   [Opponent's Turn] While this Digimon is [Jesmon GX], all of your Digimon gain ＜Reboot＞ and
//!     ＜Blocker＞.
//! [Security] (none)
//! Q&A: Q4392-Q4397 — "isn't affected by [...] effects" prevents the Digimon from being affected by
//!   effects (it can still be chosen / given an effect, but won't be affected); a triggered effect granted
//!   to it won't trigger while it is unaffected.

use crate::card_query::catalog::bt20_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_059::DEDIGIVOLVE_PICK;

/// Q1827: both source brackets require exact names, not the X-Antibody trait.
fn has_gankoomon_or_xantibody_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt20_059::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt20_059::NAME_EXACT_2)
}

/// `[When Digivolving]`: ＜De-Digivolve 2＞ 1 opponent, then (if [Gankoomon]/[X-Antibody] under) make all
/// your Digimon immune to opponent Digimon effects until end of opp turn.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    if ops.is_empty() {
        grant_immunity(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            grant_immunity(ctx, me)
        }))
    }
}

fn grant_immunity(ctx: &Ctx, me: Iid) -> RunResult {
    if !has_gankoomon_or_xantibody_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: Some(Immunity::OpponentDigimonEffects),
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Opponent's Turn]` board-grant predicate: a recipient with [Sistermon]/[Huckmon] in name OR the
/// [Royal Knight] trait.
fn sistermon_huckmon_or_rk(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
        || d.matches_name(&query::PRINTED_2)
        || crate::card_query::catalog::bt20_059::TRAIT_EXACT_1.matches(&d)
}
/// Inherited `[Opponent's Turn]` grant — live only while the carrier (its top) is [Jesmon GX].
fn inherited_jesmon_gx_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_3))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-059",
    name: "ガンクゥモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Black/Red Lv.5 cost 5 = TWO single-colour OR lines (§4-24; the req colour red differs from the
        // mono-black card colour).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gankoomon]: Cost 2 (Digimon name_exact).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンクゥモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if [Gankoomon] or [X Antibody] is in this Digimon's digivolution cards, until the end of your opponent's turn, none of your Digimon are affected by your opponent's Digimon's effects.",
            "【進化時】相手のデジモン1体を≪退化2≫。その後、このデジモンの進化元に｢ガンクゥモン｣/｢X抗体｣があるなら、相手のターン終了まで、自分のデジモン全ては相手のデジモンの効果を受けない。",
            "【進化時】將對方1隻數碼寶貝《退化2》。之後，若此數碼寶貝的進化元中有「頑固獸」/「X抗體」，在對方回合結束前，我方全數數碼寶貝不受對方數碼寶貝的效果影響。",
            "【进化时】将对方的1只数码宝贝《退化2》。此后，若此数码宝贝的进化源中存在“顽固兽”/“X抗体”，则直到对方的回合结束为止，我方所有数码宝贝不受到对方数码宝贝的效果影响。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[
        // [Opponent's Turn] all your [Sistermon]/[Huckmon]/[Royal Knight] gain ＜Reboot＞+＜Blocker＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(sistermon_huckmon_or_rk),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::Keyword(Property::Reboot),
                    Modifier::Keyword(Property::Blocker),
                ],
            },
        },
        // Inherited [Opponent's Turn]: while the carrier is [Jesmon GX], all your Digimon gain ＜Reboot＞+＜Blocker＞.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourAll,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: inherited_jesmon_gx_grant_condition,
                grants: &[
                    Modifier::Keyword(Property::Reboot),
                    Modifier::Keyword(Property::Blocker),
                ],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Gankoomon] under-card (so the immunity branch fires) — Lv.6.
    static GANKO: CardDef = CardDef {
        number: "T-GANKO",
        name: "ガンクゥモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Huckmon]-name ally (gets the board grant).
    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "バオハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain ally (does NOT match the board grant).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_lines_special_line_and_xantibody() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1),
            "single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンクゥモン") && r.cost == 2),
            "[Gankoomon]: Cost 2 special line"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody HYPHEN canonical"
        );
    }

    // [When Digivolving]: ＜De-Digivolve 2＞ + (with a [Gankoomon] under) all your Digimon become immune
    // to opponent Digimon effects.
    #[test]
    fn when_digivolving_dedigivolves_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &GANKO, &OPP, &OPP_TOP, &OPP_BASE, &HUCK]);
        let mut g = base();
        // Digivolve [Gankoomon] (iid 1) INTO Gankoomon (X Antibody) — so a [Gankoomon] under-card exists.
        g.players[0].battle.push(inst(1, &["T-GANKO"]));
        g.players[0].battle.push(inst(2, &["T-HUCK"])); // an ally to receive immunity
        g.players[0].hand = vec!["BT20-059".into()];
        g.players[0].deck = vec!["T-GANKO".into()];
        // Opponent with a 3-card stack → ＜De-Digivolve 2＞ trims 2.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ trimmed the top 2 cards"
        );
        // Both the Gankoomon (X Antibody, iid 1) and the ally (iid 2) are immune to opponent Digimon effects.
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "the digivolved Gankoomon (X Antibody) is immune"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "the ally Digimon is immune"
        );
    }

    // [Opponent's Turn]: all your [Huckmon]/[Sistermon]/[Royal Knight] gain ＜Reboot＞+＜Blocker＞; a plain
    // ally does not. The grant is OPPONENT-turn only.
    #[test]
    fn opponent_turn_grants_reboot_blocker_to_matching() {
        let reg = Registry::new(vec![&CARD, &HUCK, &PLAIN]);
        let mut g = base();
        g.turn = 1; // the opponent's turn → the [Opponent's Turn] grant is live
        g.players[0].battle.push(inst(1, &["BT20-059"])); // the source (a [Royal Knight] itself)
        g.players[0].battle.push(inst(2, &["T-HUCK"])); // a [Huckmon] ally → gets the grant
        g.players[0].battle.push(inst(3, &["T-PLN"])); // a plain ally → no grant
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 2, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "[Huckmon] ally gains ＜Reboot＞"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Huckmon] ally gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Reboot),
            "plain ally does NOT gain ＜Reboot＞"
        );
        // The grant is OPPONENT-turn only — on the controller's own turn it is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "no grant on the controller's own turn"
        );
    }

    // The immunity branch does NOT fire without a [Gankoomon]/[X-Antibody] under-card.
    // Discriminators. Both printed brackets are bare (｢ガンクゥモン｣/｢X抗体｣, half-width on
    // this card's face), so both are §2-3-1-2 EXACT names per Q1827. Two shapes that the previous
    // `name_contains` + trait read wrongly accepted must now be rejected, and the card actually
    // NAMED [X Antibody] must be accepted.
    #[test]
    fn under_card_brackets_are_exact_names() {
        // Only the [X-Antibody] TRAIT — the old read accepted it, Q1827 says it does not count.
        static XTRAIT: CardDef = CardDef {
            number: "T-XTR",
            name: "Traitmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        // Name merely CONTAINS [Gankoomon] — the old `name_contains` read accepted it.
        static LOOKALIKE: CardDef = CardDef {
            number: "T-GKX",
            name: "ガンクゥモンX抗体",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        // The Option literally NAMED [X Antibody] (BT9-109's shape), carrying no such trait.
        static XNAMED: CardDef = CardDef {
            number: "T-XNM",
            name: "X抗体",
            card_type: CardType::Option,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        for (under, expected) in [("T-XTR", false), ("T-GKX", false), ("T-XNM", true)] {
            let reg = Registry::new(vec![
                &CARD, &SRC5, &XTRAIT, &LOOKALIKE, &XNAMED, &OPP, &OPP_TOP, &OPP_BASE,
            ]);
            let mut g = base();
            // A plain Lv.5 top over the under-card being tested; digivolving buries both.
            g.players[0].battle.push(inst(1, &[under, "T-SRC5"]));
            g.players[0].hand = vec!["BT20-059".into()];
            g.players[0].deck = vec!["T-SRC5".into()];
            g.players[1]
                .battle
                .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPP"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    // §16-12: declare the full peel (what the engine used to do on its own).
                    DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle, "{under}: the run drained");
            assert_eq!(
                crate::collect_modifiers(e.committed(), &reg, 1)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                expected,
                "{under}: immunity granted == under-card is EXACTLY named [Gankoomon]/[X Antibody]"
            );
        }
    }

    #[test]
    fn no_immunity_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &OPP_TOP, &OPP_BASE]);
        let mut g = base();
        // Digivolve a plain Lv.5 (NOT [Gankoomon]) INTO Gankoomon (X Antibody) — no qualifying under-card.
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-059".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "no immunity without a [Gankoomon]/[X-Antibody] under-card (T-SRC5 is neither)"
        );
    }

    #[test]
    fn inherited_keyword_changes_battle_outcome() {
        static HOST: CardDef = CardDef {
            number: "TEST-KW-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            name: "ジエスモンGX",
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        ));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            false,
        );
    }
}
