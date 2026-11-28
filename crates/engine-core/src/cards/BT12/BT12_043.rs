//! BT12-043 ShineGreymon（シャイングレイモン） — Yellow/Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Light Dragon],
//! Vaccine.
//! Digivolve: Yellow/Red Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[RizeGreymon] in name
//!         [When Digivolving] For each yellow and/or red Tamer you have in play, 1 of your opponent's
//!           Digimon and all of your opponent's Security Digimon get -3000 DP for the turn.
//!         [Your Turn] All of your [Marcus Damon]s in play get +3000 DP and gain ＜Security Attack +1＞.
//!           (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q2173, Q2174.

use crate::card_query::catalog::bt12_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_043::DEBUFF_PROMPT;

fn yellow_red_tamer_count(ctx: &Ctx) -> i32 {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Yellow) || d.has_color(Color::Red))
            })
        })
        .count() as i32
}

fn when_digivolving_debuff(ctx: &Ctx) -> RunResult {
    let count = yellow_red_tamer_count(ctx);
    if count == 0 {
        return Ok(Outcome::Nothing); // "for each … Tamer" — none → nothing happens
    }
    let delta = -3000 * count;
    let opp = 1 - ctx.controller;
    let mut ops = Vec::new();
    // "1 of your opponent's Digimon" — choose ONE; it gets the full -3000*count (Q2173).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta,
            duration: Duration::ThisTurn,
        });
    }
    // "and all of your opponent's Security Digimon" — the same -3000*count to the opponent's security.
    ops.push(Op::ModifySecurityDp {
        player: opp,
        delta,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-043",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[RizeGreymon] in name
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ライズグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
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
            "[When Digivolving] For each yellow and/or red Tamer you have in play, 1 of your opponent's Digimon and all of your opponent's Security Digimon get -3000 DP for the turn.",
            "【進化時】このターンの間、黄か赤の自分のテイマー1体ごとに、相手のデジモン1体とセキュリティデジモン全てをDP-3000。",
            "【進化時】此回合內，我方每有1隻黃色或紅色馴獸師，對方1隻數碼寶貝和安全區的數碼寶貝全體DP值-3000。",
            "【进化时】本回合中，我方的场上每存在1张黄色或红色驯兽师，对方1只数码宝贝和所有安防数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_debuff(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Your Turn] All of your [Marcus Damon]s in play get +3000 DP and gain ＜Security Attack +1＞.
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|d| d.matches_name(&query::PRINTED_1)),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Dp(3000),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RIZE: CardDef = CardDef {
        number: "T-RIZE",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn special_digivolve_from_rizegreymon_name() {
        let special = CARD
            .digivolve
            .iter()
            .find(|r| r.name == Some("ライズグレイモン"))
            .expect("special line");
        assert_eq!(special.level, Some(5));
        assert_eq!(special.cost, 3);
    }

    // [When Digivolving] with 1 yellow Tamer: chosen opp Digimon gets -3000.
    #[test]
    fn when_digivolving_debuffs_chosen_per_tamer() {
        let reg = Registry::new(vec![&CARD, &RIZE, &YELLOW_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RIZE"], false)); // digivolve source
        g.players[0].battle.push(inst(2, &["T-YT"], false)); // 1 yellow Tamer
        g.players[0].hand = vec!["BT12-043".into()];
        g.players[0].deck = vec!["T-RIZE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // opponent Digimon (8000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // RIZE (Yellow Lv.5) now satisfies both the split Yellow colour line and the
            // named [RizeGreymon] line — a `ChooseMode` cost pick precedes the debuff target pick;
            // it's answered here (index 0) before the ChooseDigimon branch below runs.
            if matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseMode { .. })
            ) {
                r = e.answer_choice(Answer::Number(0));
                continue;
            }
            let opts: Vec<crate::Iid> = e
                .decision()
                .and_then(|d| match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Some(options.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            r = if opts.contains(&10) {
                e.answer_choice(Answer::Iids(vec![10]))
            } else if !opts.is_empty() {
                e.answer_choice(Answer::Iids(opts.into_iter().take(1).collect()))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "opponent 8000 - 3000 (one yellow Tamer) = 5000"
        );
    }

    // Regression: "each yellow and/or red Tamer" counts CURRENT colour — a printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) is the second Tamer, so the debuff is
    // -6000. (The printed read counted 1 ⇒ -3000.)
    #[test]
    fn when_digivolving_counts_a_tamer_that_is_red_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RIZE, &YELLOW_TAMER, &BLUE_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RIZE"], false));
        g.players[0].battle.push(inst(2, &["T-YT"], false));
        let mut tamer = inst(3, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT12-043".into()];
        g.players[0].deck = vec!["T-RIZE".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0), Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            2000,
            "the blue-printed Tamer is red NOW ⇒ 2 Tamers ⇒ 8000 − 6000"
        );
    }

    // [Your Turn] persistent: a [Marcus Damon] Tamer gains ＜Security Attack +1＞ (Q2174).
    #[test]
    fn marcus_gains_security_attack_on_your_turn() {
        static MARCUS: CardDef = CardDef {
            number: "T-MARC",
            name: "大門大",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MARCUS]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-043"], false)); // ShineGreymon (the source)
        g.players[0].battle.push(inst(2, &["T-MARC"], false)); // a Marcus Tamer
        g.players[0].battle[1].buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "Marcus Damon gains ＜Security Attack +1＞ on your turn"
        );
    }
}
