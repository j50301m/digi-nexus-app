//! BT23-032 Shakkoumon（シャッコウモン） — Digimon / Yellow·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Free /
//!   [Mutant]/[Hudie]/[CS].
//! Digivolve: Yellow/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//!   [DNA Digivolve] Yellow Lv.4 + black/blue Lv.4: Cost 0 (the black/blue OR = TWO `DnaReq` lines).
//! [Effect]
//!   [When Digivolving] Until your opponent's turn ends, give 1 of their Digimon "[Start of Your
//!     Main Phase] This Digimon attacks." Then, if DNA digivolving, ＜De-Digivolve 1＞ 1 of their
//!     Digimon.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower yellow, black or [CS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//!   (Rule) Trait: Has [Angel] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 level 4 or lower yellow, black or [CS] trait Digimon card from its
//!     digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A: Q5277 — the forced-attack grant may target an effect-immune Digimon (it just won't trigger
//!   while immune — the immunity chokes handle suppression). Q5278/Q5279 — the play pool = a Lv.4-
//!   or-lower YELLOW or BLACK Digimon card, OR a Lv.4-or-lower [CS]-trait Digimon card. Q6250
//!   (unanswered) — ＜Barrier＞-prevent then the leave box: the §15-8-5 prevent polls run first; a
//!   prevented leave never reaches this `WouldLeaveSelf` trigger.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_032::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt23_032::GRANT_PICK;
use crate::decision::prompt::catalog::bt23_032::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_032::PLAY_PICK;

/// Q5278/Q5279: a Lv.4-or-lower Digimon card that is yellow OR black OR has the [CS] trait.
fn le4_yellow_black_or_cs(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (d.printed_colors().contains(&Color::Yellow)
            || d.printed_colors().contains(&Color::Black)
            || crate::card_query::catalog::bt23_032::TRAIT_EXACT_1.matches(&d))
}

/// `[When Digivolving]`: grant the forced-attack body to 1 opponent Digimon; then, if DNA
/// digivolving, ＜De-Digivolve 1＞ 1 opponent Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Event::Digivolved { dna, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Q5277: the grant may land on an effect-immune Digimon (the trigger is then suppressed by
    // the immunity chokes) — no immunity pre-filter here.
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
        ops.push(Op::GrantEffect {
            targets: vec![t],
            source: "BT23-032".to_string(),
            effect_idx: 1, // the granted forced-attack body below
            expires: until_their_turn_end(ctx),
        });
    }
    let dedigivolve = move |ctx: &Ctx| {
        if dna
            && let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        {
            return Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]));
        }
        Ok(Outcome::Nothing)
    };
    if ops.is_empty() {
        dedigivolve(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| dedigivolve(ctx)))
    }
}

/// GRANTED body (`ActiveAt::Granted`, `When::StartOf(Main)`): the host Digimon attacks at the
/// start of its controller's main phase (the ST15-16/BT16-058 forced-attack idiom).
fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[All Turns][OPT]` (top + inherited): when this Digimon would leave other than by YOUR effects,
/// you may play 1 Lv.≤4 yellow/black/[CS] Digimon card from its digivolution cards for free.
fn would_leave_play_under(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    // "other than by your effects" — an own-effect leave is excluded; a battle/rule leave
    // (`by_player: None`) and an opponent-effect leave both qualify.
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Digivolution cards only — never the active top (the window's index domain).
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| le4_yellow_black_or_cs(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-032",
    name: "シャッコウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Yellow Lv.4 + black/blue Lv.4: Cost 0 — the black/blue OR = two lines.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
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
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    traits: &[
        crate::TypeTrait::MUTANT,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    rule_traits: &["天使型"],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Until your opponent's turn ends, give 1 of their Digimon \"[Start of Your Main Phase] This Digimon attacks.\" Then, if DNA digivolving, ＜De-Digivolve 1＞ 1 of their Digimon.",
                "【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。その後、ジョグレス進化していたなら、相手のデジモン1体を≪退化1≫。",
                "【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。之後，若進行合體進化，將對方1隻數碼寶貝《退化1》。",
                "【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。此后，若进行了合步进化，则将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower yellow, black or [CS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか黄/黒のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「CS」特徵或黃色/黑色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“CS”特征或黄色/黑色的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 level 4 or lower yellow, black or [CS] trait Digimon card from its digivolution cards without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、Lv.4以下の、特徴に「CS」を持つか黄/黒のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張Lv.4以下、擁有「CS」特徵或黃色/黑色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张等级不高于Lv.4，且拥有“CS”特征或黄色/黑色的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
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
        // effect_idx 1 = the GRANTED forced-attack body (ActiveAt::Granted keeps it out of the
        // printed sweeps; it fires only once installed onto an opponent Digimon).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yell4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BK4: CardDef = CardDef {
        number: "T-BK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An Option that deletes 1 chosen Digimon of the picked side (effect-driven deletion driver).
    fn del_any(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::any_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_any(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.dna.len(), 2, "black/blue OR = two DnaReq lines");
        assert!(
            CARD.dna
                .iter()
                .all(|r| r.cost == 0 && r.left.color == Some(Color::Yellow))
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            test_base_traits(&CARD).any(|t| t == "天使型"),
            "(Rule) Trait: Has [Angel] Type"
        );
    }

    // DNA digivolve (Y4 + Bk4, cost 0): the forced-attack body is granted to one opponent Digimon
    // AND the "if DNA digivolving" ＜De-Digivolve 1＞ fires.
    #[test]
    fn dna_digivolve_grants_forced_attack_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &Y4, &BK4, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-BK4"]));
        g.players[0].hand = vec!["BT23-032".into()];
        g.players[0].deck = vec!["T-Y4".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DEDIGI_PICK) {
                assert!(
                    e.game().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .unwrap()
                        .installed()
                        .iter()
                        .any(|ins| ins.source == "BT23-032")
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "DNA cost 0");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(
            opp.installed().iter().any(|ins| ins.source == "BT23-032"),
            "the forced-attack body was granted"
        );
        assert_eq!(
            opp.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 1＞ trashed the opponent's top stacked card"
        );
    }

    // A NORMAL digivolve (the Lv.4 [CS]-less yellow line): the grant fires, the DNA half doesn't.
    #[test]
    fn normal_digivolve_skips_the_dna_half() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].hand = vec!["BT23-032".into()];
        g.players[0].deck = vec!["T-Y4".into(); 2];
        g.players[1].battle.push(inst(20, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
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
            .find(|i| i.iid == 20)
            .expect("opp");
        assert!(opp.installed().iter().any(|ins| ins.source == "BT23-032"));
        assert_eq!(
            opp.stack().len(),
            2,
            "not a DNA digivolution → no ＜De-Digivolve＞"
        );
    }

    // effect_idx 1 (ActiveAt::Granted, StartOf(Main)): a Digimon carrying the granted body attacks
    // at the start of its controller's main phase.
    #[test]
    fn granted_body_forces_attack_at_start_of_main() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // the granted body's controller's turn
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5; // odd parity matches turn 1
        g.next_iid = 40;
        let mut carrier = inst(1, &["T-OPP4"]); // 5000 DP attacker
        carrier.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT23-032".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::Permanent,
            granter: None,
            granted_source: None,
        });
        g.players[1].battle.push(carrier);
        g.players[0].security = vec!["T-OPP3".into()]; // 3000 DP — the attacker survives (and suspends)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the granted body forced the carrier to attack (suspended as part of attacking)"
        );
    }

    // Inherited box: Shakkoumon buried under a top card; an OPPONENT-effect deletion of the whole
    // carrier lets a Lv.≤4 yellow under-card (below Shakkoumon in the same stack) be played free.
    #[test]
    fn inherited_would_leave_by_opponent_effect_plays_under_card() {
        static TOPCARD: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &Y4, &TOPCARD, &OPP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-Y4", "BT23-032", "T-TOP"]));
        g.players[1].battle.push(inst(20, &["T-OPP4"])); // the §4-22 red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier still leaves (a non-preventing trigger)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "the Lv.4 yellow under-card was played for free"
        );
    }

    // WouldLeaveSelf: an OPPONENT-effect deletion lets a Lv.≤4 yellow under-card be played free.
    #[test]
    fn would_leave_by_opponent_effect_plays_under_card() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4", "BT23-032"]));
        g.players[1].battle.push(inst(20, &["T-OPP4"])); // the §4-22 red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shakkoumon still leaves (a non-preventing trigger)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "the Lv.4 yellow under-card was played for free"
        );
    }

    // "Other than by YOUR effects": an own-effect deletion never offers the gate.
    #[test]
    fn own_effect_leave_does_not_offer_the_play() {
        let reg = Registry::new(vec![&CARD, &Y4, &OPP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        // The red DELETER needs a red source; give p0 one red card via the OPP4 def.
        g.players[0].battle.push(inst(1, &["T-Y4", "BT23-032"]));
        g.players[0].battle.push(inst(2, &["T-OPP4"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("the leave gate must not be offered for an own-effect leave")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "deleted");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-Y4")),
            "no under-card play on an own-effect leave"
        );
    }
}
