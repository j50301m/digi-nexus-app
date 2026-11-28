//! BT22-093 Ami Aiba（相羽アミ） — Tamer / White / play 4 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon with the [CS] trait, if it has a
//!     digivolution card with the same level as the digivolved Digimon, by suspending this Tamer, that
//!     Digimon may digivolve into a Digimon card with the [CS] trait in the hand without paying the cost.
//! [Security]
//!   [Security] Play this card without paying the cost.
//! Q&A: Q4964 — the [Your Turn] effect activates only when a Digimon digivolves into a [CS] Digimon
//!   that HAS a same-level digivolution card; after the free digivolve, a 2nd copy of Ami can't fire
//!   (the freshly-digivolved Digimon no longer has a same-level card).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_093::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt22_093::SUSPEND_GATE;

/// A [CS]-trait Digimon card (the digivolve-into hand target). "a Digimon card" excludes Digi-Eggs
/// (Mother Eater is a [CS] Digi-Egg, never a valid digivolve target), so gate on `Digimon` exactly.
fn cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_093::TRAIT_EXACT_1.matches(&d)
}

/// `(hand index, card)` for every [CS] Digimon card in hand `host` may digivolve into — the
/// engine's own enumeration on the axes the op below declares.
fn cs_hand_slots(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt22_093::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &cs_digimon,
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn]` board observer: when your Digimon digivolves into a [CS] Digimon that has a same-level
/// digivolution card, by suspending this Tamer, that Digimon may digivolve into a [CS] Digimon in hand
/// for free.
const ON_YOUR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid: dvd, .. } = &ctx.event else {
            return false;
        };
        let dvd = dvd.clone();
        let Some(inst) = ctx.game.instance(&dvd) else {
            return false;
        };
        // "into a Digimon with the [CS] trait" — read the digivolved Digimon's top card.
        let Some(top_def) = top_card_def(ctx.game, ctx.registry, dvd) else {
            return false;
        };
        if !crate::card_query::catalog::bt22_093::TRAIT_EXACT_1.matches(&top_def) {
            return false;
        }
        // "if it has a digivolution card with the same level as the digivolved Digimon" (Q4964). A
        // level-less top (e.g. an Eater form) can't have a matching level → no activation. §8-1 reads
        // the PRINTED level of the digivolved card.
        let lvl = top_def.printed_level();
        if !lvl.exists() {
            return false;
        }
        let has_same_level = inst
            .under_cards(ctx.registry)
            .any(|(_, d)| d.printed_level() == lvl);
        if !has_same_level {
            return false;
        }
        // §15-7 "by suspending this Tamer": unavailable when already suspended (this also caps the effect
        // to one fire until Ami unsuspends, so the free digivolve it grants can't re-trigger this Ami).
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, me) {
            return false;
        }
        // §15-7-5: whether the hand holds a [CS] Digimon card is the benefit's business — read after
        // paying. §8-1-1 / Q1740: "without paying the cost" waives the MEMORY cost only, NOT the
        // digivolution requirements.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid: dvd, .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let dvd = dvd.clone();

            // §15-7-2 / §15-8-3-7: the hand slots are read, and chosen, on the post-cost board.
            let cands = cs_hand_slots(ctx, dvd.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: dvd,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt22_093::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-093",
    name: "相羽アミ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon with the [CS] trait, if it has a digivolution card with the same level as the digivolved Digimon, by suspending this Tamer, that Digimon may digivolve into a Digimon card with the [CS] trait in the hand without paying the cost.",
                "【自分のターン】自分のデジモンが特徴に「CS」を持つデジモンに進化したとき、そのデジモンの進化元に進化したデジモンとLv.の同じカードがあるなら、このテイマーをレストさせることで、そのデジモンを手札の特徴に「CS」を持つデジモンカードにコストを支払わずに進化できる。",
                "【我方回合】我方數碼寶貝進化成擁有「CS」特徵的數碼寶貝時，若該數碼寶貝的進化元中有與進化的數碼寶貝相同Lv.的卡片，使此馴獸師休息，該數碼寶貝不需耗費消耗值即可進化成手牌中擁有「CS」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进化成拥有“CS”特征的数码宝贝时，若该数码宝贝进化源中存在与进化成的数码宝贝Lv.数值相同的卡牌，则可将此驯兽师转换为休息状态，并可以不支付费用将该数码宝贝进化成手牌中拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOUR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The digivolved CS Digimon (Lv.5, [CS]). Two exact-level lines so the SAME card can be
    // digivolved onto a Lv.5 source (same level as itself) or a Lv.4 one — only ever one line
    // qualifies at a time, so the engine never raises a cost-line `ChooseMode`.
    static CS_TOP: CardDef = CardDef {
        number: "T-CSTOP",
        name: "CSTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::White],
                level: Some(5),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                colors: &[Color::White],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
        ],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static LV5_UNDER: CardDef = CardDef {
        number: "T-U5",
        name: "Under5mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.4 White source: legal to digivolve T-CSTOP off, but NOT the same level as it.
    static LV4_UNDER: CardDef = CardDef {
        number: "T-U4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CS_HAND: CardDef = CardDef {
        number: "T-CSHAND",
        name: "CSHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        // A Lv.5 White digivolve line so it ACCEPTS the CS Lv.5 source (T-CSTOP) — the free digivolve
        // is requirement-enforced (§8-1-1), so the target must carry a matching line.
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A [CS] Lv.6 hand card WHOSE line does NOT accept a Lv.5 source (requires Lv.4) — must be
    // excluded from the free-digivolve pool (requirements enforced).
    static CS_HAND_BADLINE: CardDef = CardDef {
        number: "T-CSBAD",
        name: "CSBadmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: opponent has a Digimon → 1 memory on the committed board.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // empty breeding + empty egg deck → advancing asks nothing
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-093"]));
        g.players[1].battle.push(inst(5, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert_eq!(c.memory, 3, "the start-of-main clause gained 1 memory");
    }

    // [Start of Your Main Phase]: opponent has NO Digimon → memory untouched.
    #[test]
    fn start_of_main_no_memory_when_opponent_empty() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-093"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 2);
    }

    /// Digivolve T-CSTOP (a [CS] Lv.5) from hand onto the battle Digimon iid 2, whose stack starts
    /// as `source` — with Ami (iid 1) out and `hand_extra` behind the digivolving card.
    fn digivolve_into_cs_top(source: &str, hand_extra: &str, script: &[Answer]) -> Game {
        digivolve_into_cs_top_multi(source, &[hand_extra], script).0
    }

    /// As above, but with several cards behind the digivolving one, and returning every card list
    /// the run offered.
    fn digivolve_into_cs_top_multi(
        source: &str,
        hand_extras: &[&str],
        script: &[Answer],
    ) -> (Game, Vec<Vec<CardId>>) {
        let reg = Registry::new(vec![
            &CARD,
            &CS_TOP,
            &LV5_UNDER,
            &LV4_UNDER,
            &CS_HAND,
            &CS_HAND_BADLINE,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-093"])); // Ami, unsuspended
        g.players[0].battle.push(inst(2, &[source]));
        g.players[0].hand = vec!["T-CSTOP".into()];
        g.players[0]
            .hand
            .extend(hand_extras.iter().map(|c| (CardId::from(*c)).into()));
        // §8-1-3 draw: a non-[CS] filler, so it cannot join the free-digivolve candidate pool.
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            script,
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    offered.push(options.clone());
                }
            },
        );
        (e.committed().clone(), offered)
    }

    // [Your Turn] board observer: a friendly Digimon digivolved into a [CS] Digimon WITH a same-level
    // under-card → Ami suspends and the hand [CS] card lands on the stack without paying its cost.
    #[test]
    fn board_observer_suspends_and_free_digivolves() {
        let c = digivolve_into_cs_top(
            "T-U5",
            "T-CSHAND",
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let ami = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ami");
        assert!(ami.suspended, "the §15-7 cost suspended this Tamer");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved Digimon");
        assert_eq!(
            host.stack(),
            vec![
                "T-U5".to_string(),
                "T-CSTOP".to_string(),
                "T-CSHAND".to_string()
            ],
        );
        assert_eq!(
            c.memory,
            10 - 3,
            "only the declared digivolve cost 3 was paid — the granted one was free"
        );
    }

    // §15-7-5: the suspend is offered and paid even when the only [CS] hand card's line cannot
    // take the source, and the digivolution that follows simply does not happen.
    #[test]
    fn the_suspend_gate_is_offered_with_no_hand_card_whose_line_accepts() {
        // T-CSBAD is [CS] Lv.6 but its line requires a Lv.4 source, and the source here is Lv.5.
        // No candidate → the target pick is never asked, so the script holds only the gate.
        let c = digivolve_into_cs_top("T-U5", "T-CSBAD", &[Answer::Bool(true)]);
        let ami = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ami");
        assert!(
            ami.suspended,
            "the cost was really paid even though nothing could be digivolved into"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-CSBAD"));
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved Digimon");
        assert_eq!(
            host.stack(),
            vec!["T-U5".to_string(), "T-CSTOP".to_string()],
            "and no free digivolve happened"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — beside a
    // [CS] card whose line does accept the Lv.5 source, T-CSBAD (Lv.4 line) is not offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let (c, offered) = digivolve_into_cs_top_multi(
            "T-U5",
            &["T-CSBAD", "T-CSHAND"],
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        assert_eq!(
            offered,
            vec![vec!["T-CSHAND".to_string()]],
            "only the card a printed line accepts is a candidate"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved Digimon");
        assert_eq!(
            host.stack(),
            vec![
                "T-U5".to_string(),
                "T-CSTOP".to_string(),
                "T-CSHAND".to_string()
            ],
            "the accepted card landed on the stack"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-CSBAD"));
        assert_eq!(
            c.memory,
            10 - 3,
            "only the declared digivolve cost was paid"
        );
    }

    // No same-level under-card → the observer does not activate (Q4964).
    #[test]
    fn board_observer_requires_same_level_under_card() {
        // Lv.4 under a Lv.5 top: the "same level as the digivolved Digimon" gate fails.
        let c = digivolve_into_cs_top("T-U4", "T-CSHAND", &[]);
        let ami = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ami");
        assert!(!ami.suspended);
        assert!(c.players[0].hand.iter().any(|x| x == "T-CSHAND"));
    }

    // [Security]: checked off the top of security, Ami plays herself for free.
    #[test]
    fn security_plays_this_card_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks, so p0's security is what gets checked
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[0].security = vec!["BT22-093".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-093")),
            "the [Security] effect played Ami into the battle area"
        );
        assert!(c.players[0].security.is_empty());
        assert_eq!(c.memory, -3, "played without paying its cost 4");
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the free digivolve never lands —
    // and the hand pick is never asked, because it lives after the cost (the script would panic on
    // an unspent answer if it were still asked first).
    #[test]
    fn a_suspend_locked_ami_digivolves_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![
            &CARD,
            &CS_TOP,
            &LV5_UNDER,
            &LV4_UNDER,
            &CS_HAND,
            &CS_HAND_BADLINE,
            &OPP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT22-093"])));
        g.players[0].battle.push(inst(2, &["T-U5"]));
        g.players[0].hand = vec!["T-CSTOP".into(), "T-CSHAND".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended)
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved Digimon");
        assert_eq!(
            host.stack(),
            vec!["T-U5".to_string(), "T-CSTOP".to_string()],
            "the granted digivolve did not happen"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT22-093")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &CS_TOP, &LV5_UNDER, &CS_HAND, &OPP]);
            let mut g = crate::cards::common::choice_obligation_game(10, 40);
            g.players[0].battle.push(inst(1, &["BT22-093"]));
            g.players[0].battle.push(inst(2, &["T-U5"]));
            g.players[0].hand = vec!["T-CSTOP".into(), "T-CSHAND".into()];
            g.players[0].deck = vec!["T-OPP".into(); 3];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 2,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DIGIVOLVE_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("Ami")
                    .suspended
            );
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("host")
                    .stack_top()
                    .map(String::as_str),
                Some("T-CSTOP")
            );
            assert!(c.players[seat].hand.iter().any(|v| v == "T-CSHAND"));
            assert_eq!(c.memory, if seat == 0 { 7 } else { -7 });
        }
    }
}
