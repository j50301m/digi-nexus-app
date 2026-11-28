//! BT19-073 LordKnightmon (X Antibody)（ロードナイトモンX抗体）: repeated De-Digivolve, then a fresh restriction.
//! Q3134/Q5628: choose one target for N separate De-Digivolve 1 operations, not one max-N peel.
//! The Alliance aura requires an exact LordKnightmon or X Antibody source name (§2-3-1-2).

use crate::card_query::catalog::bt19_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_073::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt19_073::RESTRICT_PICK;

/// "[LordKnightmon] or [X Antibody] is in this Digimon's DIGIVOLUTION CARDS" — two BARE brackets, so
/// §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834), scanned over the under-cards ONLY (stack
/// below the active top, §4-3-2). Inlined rather than routed through
/// [`crate::cards::common::name_in_under_cards`] because this gate runs on a [`PersistentCtx`], not
/// a `Ctx`.
fn lordknightmon_or_x_antibody_under(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d))
    })
}

/// The grant reads "your DIGIMON with [Knightmon] in their texts", and `Scope::YourMatching` does
/// not filter by card type — a Tamer whose text names [Knightmon] is a recipient without this.
fn knightmon_text_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt19_073::TEXT_KNIGHTMON.matches(d)
}

/// `[All Turns]` board grant value: ＜Alliance＞ + 3000 DP while the SOURCE has [LordKnightmon]/[X
/// Antibody] in its digivolution cards. `pctx.self_iid` is the SOURCE for a `DpAndKeyword` apply, so
/// the gate reads the source's under-cards; the value lands on each matching recipient.
fn knightmon_alliance_grant_condition(pctx: &PersistentCtx) -> bool {
    lordknightmon_or_x_antibody_under(pctx)
}

fn restrict_digivolution(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Digivolve,
        duration: until_their_turn_end(ctx),
    }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let n = ctx.all_digimons(Filter::your_digimon()).len();
    if n == 0 {
        return restrict_digivolution(ctx);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return restrict_digivolution(ctx);
    };
    // Q3134/Q5628: each peel rechecks the same target's current top and immunity.
    let ops = (0..n)
        .map(|_| Op::DeDigivolve {
            iid: target.clone(),
            max: 1,
        })
        .collect();
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        restrict_digivolution(ctx)
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-073",
    name: "ロードナイトモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] [Digivolve] [LordKnightmon]: Cost 1 (bare-bracket name line).
        DigivolveReq {
            name_exact: Some("ロードナイトモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Collision, Property::Piercing],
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
            "[When Digivolving] For each of your Digimon, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, until the end of their turn, 1 of their Digimon can't digivolve.",
            "【進化時】相手のデジモン1体を自分のデジモン1体ごとに、≪退化1≫。その後、相手のターン終了まで、相手のデジモン1体は進化できない。",
            "【進化時】我方每有1隻數碼寶貝，將對方1隻數碼寶貝《退化1》。之後，在對方回合結束前，對方1隻數碼寶貝無法進化。",
            "【进化时】我方的场上每存在1只数码宝贝，将对方的1只数码宝贝《退化1》。此后，直到对方的回合结束为止，对方的1只数码宝贝无法进化。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(knightmon_text_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: knightmon_alliance_grant_condition,
            grants: &[Modifier::Keyword(Property::Alliance), Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LORD: CardDef = CardDef {
        number: "T-LORD",
        name: "ロードナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[
            crate::TypeTrait::HOLY_WARRIOR,
            crate::TypeTrait::ROYAL_KNIGHT,
        ],
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "LordKnightmon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named
    // neither [LordKnightmon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static LORD_X: CardDef = CardDef {
        number: "T-LORDX",
        name: "ロードナイトモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::HOLY_WARRIOR, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A friendly [Knightmon]-named Digimon — recipient of the ＜Alliance＞ + 3000 grant.
    static KNIGHT: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Tamer whose TEXT names [Knightmon] (BT10-092 Nene Amano is one of the shared allowlist's
    // non-Digimon members). The grant reads "your DIGIMON", so this must not receive it.
    static TAMER_TEXT: CardDef = CardDef {
        number: "BT10-092",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    // A friendly NON-[Knightmon] Digimon — NOT a recipient.
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent with a 3-card stack (Lv.4/Lv.5/Lv.6) to ＜De-Digivolve＞.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OM",
        name: "OppMid",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_BOT: CardDef = CardDef {
        number: "T-OB",
        name: "OppBot",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_name_line_and_icons() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-073"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "printed ＜Piercing＞"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ロードナイトモン") && r.cost == 1)
        );
        // X-Antibody = HYPHEN trait; the name keeps the space.
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "X抗体"),
            "hyphenated canonical trait"
        );
        assert_eq!(
            CARD.name, "ロードナイトモンX抗体",
            "the NAME keeps the space"
        );
    }

    // Two separate peels finish before the restriction is selected.
    #[test]
    fn when_digivolving_dedigivolves_by_your_digimon_count_and_restricts() {
        let reg = Registry::new(vec![
            &CARD, &LORD, &KNIGHT, &OPP_TOP, &OPP_MID, &OPP_BOT, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // p0 has a [LordKnightmon] to digivolve onto + ANOTHER friendly Digimon → N = 2 after digivolve.
        g.players[0].battle.push(inst(1, &["T-LORD"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        g.players[0].hand = vec!["BT19-073".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        // p0 also gets a security card so the digivolve is unremarkable; opp has a 3-card stack to de-digi.
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OM", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-LORD matches both the colour Lv.5 lines (cost 4) and the [LordKnightmon] name line
                // (cost 1) — answer the digivolve cost-line choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().expect("decision").prompt.label.as_ref() == Some(&RESTRICT_PICK)
                    {
                        assert_eq!(
                            e.game().players[1].battle[0].stack(),
                            &["T-OB".to_string()],
                            "both De-Digivolve steps finish before the restriction question"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Keep the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "two De-Digivolve 1 operations trashed two top cards (3 → 1)"
        );
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OB"),
            "down to the Lv.4 base"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "the opponent can't digivolve"
        );
    }

    #[test]
    fn restriction_rechecks_a_target_that_became_a_tamer() {
        let reg = Registry::new(vec![
            &CARD,
            &LORD,
            &KNIGHT,
            &TAMER_TEXT,
            &OPP_TOP,
            &OPP_MID,
            &OPP_BOT,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-LORD"]), inst(2, &["T-KN"])];
        g.players[0].hand = vec!["BT19-073".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(10, &["BT10-092", "T-OM", "T-OT"]), inst(11, &["T-OB"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut restricted = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&RESTRICT_PICK) =>
                {
                    assert_eq!(options, vec![11]);
                    assert_eq!(
                        e.game().players[1].battle[0].stack(),
                        &["BT10-092".to_string()]
                    );
                    restricted = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                kind => panic!("unexpected question: {kind:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(restricted);
        assert!(
            crate::collect_modifiers(e.game(), &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Digivolve))
        );
        assert!(
            !crate::collect_modifiers(e.game(), &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Digivolve))
        );
    }

    // [All Turns] grant: a LordKnightmon X over a [LordKnightmon] (so [LordKnightmon] is an under-card)
    // grants ＜Alliance＞ + 3000 DP to all your [Knightmon]-text Digimon (and to itself).
    #[test]
    fn grant_alliance_and_dp_while_lord_or_x_under() {
        let reg = Registry::new(vec![&CARD, &LORD, &KNIGHT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // LordKnightmon X stacked over [LordKnightmon] (under-card) → the gate passes.
        g.players[0].battle.push(inst(1, &["T-LORD", "BT19-073"]));
        g.players[0].battle.push(inst(2, &["T-KN"])); // a friendly [Knightmon] recipient
        g.players[0].battle.push(inst(3, &["T-PL"])); // a friendly non-[Knightmon] — no grant
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "[Knightmon] friend gains ＜Alliance＞"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            6000 + 3000,
            "[Knightmon] friend +3000 DP"
        );
        // LordKnightmon X itself has [LordKnightmon] in its name → a recipient too.
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "the source self-qualifies"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000 + 3000,
            "the source +3000 DP"
        );
        // The non-[Knightmon] friend is untouched.
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "non-[Knightmon] friend → no grant"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            6000,
            "non-[Knightmon] friend unchanged"
        );
    }

    // Gate OFF: a hard-played LordKnightmon X (no [LordKnightmon]/[X-Antibody] under) grants nothing.
    #[test]
    fn no_grant_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &KNIGHT]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-073"])); // no under-card
        g.players[0].battle.push(inst(2, &["T-KN"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "no [LordKnightmon]/[X] under → no grant"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            6000,
            "[Knightmon] friend unchanged"
        );
    }

    // §2-3-1-2 / Q1827: an under-card that merely CONTAINS the bracket text and carries the
    // [X-Antibody] TRAIT satisfies NEITHER bracket — the persistent stays dark.
    #[test]
    fn lookalike_under_card_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &LORD_X, &KNIGHT]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LORDX", "BT19-073"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "[X-Antibody] trait / a containing name is not a card NAMED [LordKnightmon] or \
             [X Antibody]"
        );
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000, "no +3000 either");
    }

    // The other direction: a card NAMED exactly "X Antibody" (no [X-Antibody] trait) DOES light it.
    #[test]
    fn x_antibody_named_under_card_grants() {
        let reg = Registry::new(vec![&CARD, &X_ANTIBODY, &LORD_X, &KNIGHT]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-LORDX", "BT19-073"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "the [X Antibody]-NAMED digivolution card satisfies the bracket"
        );
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000 + 3000);
    }

    /// "All your DIGIMON with [Knightmon] in their texts" — a Tamer whose text names [Knightmon]
    /// is not one. `Scope::YourMatching` does not filter by card type, so without the explicit
    /// gate the shared allowlist's Tamers and Options become recipients; a keyword lands on them
    /// regardless of whether they have DP, which is what makes this observable at all.
    #[test]
    fn the_grant_reaches_digimon_only() {
        let reg = Registry::new(vec![&CARD, &LORD, &KNIGHT, &TAMER_TEXT]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LORD", "BT19-073"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        g.players[0].battle.push(inst(3, &["BT10-092"]));
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "the Digimon recipient still gains it"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "a Tamer with [Knightmon] in its text is not one of your Digimon"
        );
    }
}
