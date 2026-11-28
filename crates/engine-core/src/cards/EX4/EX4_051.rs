//! EX4-051 BlitzGreymon（ブリッツグレイモン） — Black/Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Cyborg], Virus.
//! Digivolve: Black/Red Lv.5: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Special Digivolution Condition: [Digivolve] 3 from [MetalGreymon].
//! Effect: [When Digivolving] Activate 1 of the effects below.
//!   ・ ＜De-Digivolve 1＞ 3 of your opponent's Digimon.
//!   ・ 1 of your other Digimon digivolves into a level 6 or lower Digimon card with [Garurumon] in
//!     its name in your hand without paying the cost.
//!   ・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand
//!     for the cost.
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Omnimon] in its name, trash the
//!            top card of your opponent's security stack.
//! Security: (none)
//!
//! - inherited `[When Attacking][OPT]`: if this Digimon is [Omnimon]-named, trash the opponent's
//!   security top.
//!
//! References: §8-2.

use crate::card_query::catalog::ex4_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_051::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_051::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex4_051::MODE_PROMPT;
// Mode labels matching the card's three bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex4_051::MODE_A_LABEL;
use crate::decision::prompt::catalog::ex4_051::MODE_A_PICK;
use crate::decision::prompt::catalog::ex4_051::MODE_B_LABEL;
use crate::decision::prompt::catalog::ex4_051::MODE_B_SOURCE;
use crate::decision::prompt::catalog::ex4_051::MODE_B_TARGET;
use crate::decision::prompt::catalog::ex4_051::MODE_C_LABEL;
use crate::decision::prompt::catalog::ex4_051::MODE_C_SET;

fn garurumon_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(6)
        && query::NAME_CONTAINS_GARURUMON.matches(&d)
}

fn dna_capable(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && !d.dna().is_empty()
}

fn mode_a_available(ctx: &Ctx) -> bool {
    !ctx.all_digimons(Filter::opponent_digimon()).is_empty()
}

/// The hand slots `source` may digivolve into: a Lv.≤6 [Garurumon]-named Digimon card whose
/// printed line accepts it (free is not a requirement waiver).
fn mode_b_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex4_051::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| garurumon_le6(d),
    )
}

/// The other friendly Digimon with somewhere to go, and every hand slot some source can reach.
fn mode_b_source_targets(ctx: &Ctx, me: Iid) -> (Vec<Iid>, Vec<usize>) {
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|s| !mode_b_slots(ctx, s.clone()).is_empty())
        .collect();
    let mut hand_cands: Vec<usize> = sources
        .iter()
        .flat_map(|s| mode_b_slots(ctx, s.clone()))
        .collect();
    hand_cands.sort_unstable();
    hand_cands.dedup();
    (sources, hand_cands)
}

fn mode_b_available(ctx: &Ctx, me: Iid) -> bool {
    let (sources, cands) = mode_b_source_targets(ctx, me);
    !sources.is_empty() && !cands.is_empty()
}

fn mode_c_available(ctx: &Ctx, me: Iid) -> bool {
    let others = ctx.all_digimons(Filter::your_digimon().exclude(Some(me.clone())));
    ctx.game.own_hand().iter().enumerate().any(|(hand_idx, c)| {
        ctx.registry.get(c).is_some_and(dna_capable)
            && others.iter().any(|other| {
                ctx.effect_dna_from_hand_available(hand_idx, [me.clone(), other.clone()])
            })
    })
}

fn mode_a(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let want = 3.min(opps.len()) as u8;
    let picks = ctx.pick_from_iids_prompt(opps, want, 3, &MODE_A_PICK)?;
    let ops = Simultaneous::DeDigivolve {
        targets: picks,
        max: 1,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn mode_b(ctx: &Ctx, me: Iid) -> RunResult {
    let (sources, hand_cands) = mode_b_source_targets(ctx, me);
    let opts: Vec<CardId> = hand_cands
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &MODE_B_TARGET)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = hand_cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    // Only sources the CHOSEN card's printed line accepts.
    let valid_sources: Vec<Iid> = sources
        .into_iter()
        .filter(|s| mode_b_slots(ctx, s.clone()).contains(&hand_index))
        .collect();
    let Some(source) = ctx
        .pick_from_iids_prompt(valid_sources, 1, 1, &MODE_B_SOURCE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        payment: Payment::WithoutPaying, // "without paying the cost"
        requirements: crate::effect_evolution::catalog::ex4_051::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn mode_c(ctx: &Ctx, me: Iid) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dna_capable))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // ONE window: the hand target + this Digimon (a preselected sole-option slot) + the other.
    let partners: Vec<DnaSourceCand> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
        .into_iter()
        .map(DnaSourceCand::Field)
        .collect();
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: cands,
        },
        DnaSourceSlots::Slots {
            slots: [vec![DnaSourceCand::Field(me)], partners],
            headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DIGIMON.clone()],
        },
        None,
        &MODE_C_SET,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
        hand_idx,
        sources,
        then: None,
    }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut modes: Vec<(u8, &PromptRef)> = Vec::new();
    if mode_a_available(ctx) {
        modes.push((0, &MODE_A_LABEL));
    }
    if mode_b_available(ctx, me.clone()) {
        modes.push((1, &MODE_B_LABEL));
    }
    if mode_c_available(ctx, me.clone()) {
        modes.push((2, &MODE_C_LABEL));
    }
    let chosen = match modes.len() {
        0 => return Ok(Outcome::Nothing),
        1 => modes[0].0,
        _ => {
            let labels: Vec<&PromptRef> = modes.iter().map(|(_, l)| *l).collect();
            let idx = ctx.pick_mode_prompt(&labels, &MODE_PROMPT)?;
            modes.get(idx).map(|(m, _)| *m).unwrap_or(modes[0].0)
        }
    };
    match chosen {
        0 => mode_a(ctx),
        1 => mode_b(ctx, me),
        _ => mode_c(ctx, me),
    }
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-051",
    name: "ブリッツグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
        // [Special Digivolution Condition] [Digivolve] 3 from [MetalGreymon].
        DigivolveReq {
            cost: 3,
            name_exact: Some("メタルグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Omnimon] in its name, trash the top card of your opponent's security stack.",
                "【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「奧米加獸」，從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“奥米加兽”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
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
                "[When Digivolving] Activate 1 of the effects below. ・ ＜De-Digivolve 1＞ 3 of your opponent's Digimon. ・ 1 of your other Digimon digivolves into a level 6 or lower Digimon card with [Garurumon] in its name in your hand without paying the cost. ・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand for the cost.",
                "【進化時】以下の効果から1つを発揮する。・相手のデジモン3体を≪退化1≫。・他の自分のデジモン1体を手札の名称に「ガルルモン」を含むLv.6以下のデジモンカードにコストを支払わずに進化させる。・このデジモンと他の自分のデジモンで手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【進化時】發揮以下其中1種効果。・將對方3隻數碼寶貝《退化1》。・我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「加魯魯獸」Lv.6以下的數碼寶貝卡。・使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【进化时】选择以下效果中的1个发动。\n・将对方的3只数码宝贝《退化1》。\n・不支付费用将我方另1只数码宝贝进化成手牌中的名称中包含“加鲁鲁兽”且等级不高于Lv.6的数码宝贝卡牌。\n・可以支付费用将此数码宝贝和我方另1只数码宝贝合步进化成手牌中的数码宝贝卡牌。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METALGREYMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Lv.5 Digimon over a Lv.4 under-card (so De-Digivolve strips one).
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand DNA card whose [DNA Digivolve] pair = two Lv.6 sources (cost 0): BlitzGreymon (Lv.6) +
    // a Lv.6 field partner satisfy it, so mode (c) has a legal pairing.
    static DNA_JOGRESS: CardDef = CardDef {
        number: "T-DNA",
        name: "Jogressmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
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
        ..CardDef::EMPTY
    };
    static PARTNER6: CardDef = CardDef {
        number: "T-P6",
        name: "Partner6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // SDC "[Digivolve] 3 from [MetalGreymon]" + mode (a): De-Digivolve the opponent's Lv.5 (over a
    // Lv.4) back to Lv.4.
    // An [Omnimon]-named Lv.7 body — the inherited box only fires while the carrier is [Omnimon].
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static SECFILL: CardDef = CardDef {
        number: "T-SECF",
        name: "Secfillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][OPT] (effect index 1): an [Omnimon] carrier attacking trashes the
    // opponent's top security card.
    #[test]
    fn inherited_omnimon_attack_trashes_top_security() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &OMNI, &SECFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX4-051", "T-OMNI"])); // the carrier wearing the box
        g.players[1].security = vec![
            SecCard::down("T-SECF".into()),
            SecCard::down("T-SECF".into()),
            SecCard::down("T-SECF".into()),
        ];
        g.players[1].deck = vec!["T-SECF".into(); 3];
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
        assert_eq!(
            c.players[1].security.len(),
            1,
            "1 security card trashed by the box, 1 more consumed by the attack's own check"
        );
    }

    #[test]
    fn digivolve_from_metalgreymon_mode_a_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &OPP_UNDER, &OPP5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MG"])); // the digivolve target
        g.players[0].hand = vec!["EX4-051".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        // Opponent Lv.5 stacked over a Lv.4 (De-Digivolve strips the top).
        g.players[1].battle.push(inst(10, &["T-OU", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OU"),
            "opponent De-Digivolved to Lv.4"
        );
    }

    // Mode (a)'s ＜De-Digivolve 1＞ window has to MARK the targets that picking would
    // waste. The marker comes from a dry run that answers the pick and reads the refusal the
    // resulting op recorded, so it exists only while nothing stands between this pick and its ops.
    // The mode choice ahead of it is fine — it is answered before the probe's window even opens;
    // only a question raised AFTER this pick would blind the dry run.
    #[test]
    fn mode_a_window_marks_the_targets_it_cannot_affect() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &OPP_UNDER, &OPP5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MG"]));
        // Hand holds only the card being played: no [Garurumon] (mode b) and no DNA card (mode c),
        // so the mode choice auto-resolves and the target pick is the window under test.
        g.players[0].hand = vec!["EX4-051".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O5"])); // one card → nothing to peel
        g.players[1].battle.push(inst(11, &["T-O5", "T-FILL"])); // Lv.3 on top → §16-12 floor
        g.players[1].battle.push(inst(12, &["T-OU", "T-O5"])); // really loses a card
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // A [MetalGreymon] source matches two printed lines (Black Lv.5 cost 4 / the SDC cost 3),
        // so the digivolve itself asks first. That question belongs to the ACTION, not the effect.
        assert!(
            matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseMode { .. })
            ),
            "the digivolve-line choice"
        );
        let mut r = e.answer_choice(Answer::Number(0));
        while let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseDigimon {
                options: vec![10, 11, 12],
                min: 3,
                max: 3,
                allow_none: false,
            }),
            "only mode (a) is available, so the effect's own mode choice never opens"
        );
        assert_eq!(
            probe_reasons(&e),
            vec![
                Some(NoEffectReason::NothingToPeel),
                Some(NoEffectReason::BelowFloor),
                None,
            ],
        );
    }

    // Mode (c) with a satisfiable §8-2 pair: only mode (c) is available (no opponent Digimon → no
    // mode a; hand DNA card is not a [Garurumon] → no mode b), so it auto-resolves into the DNA picks
    // and BlitzGreymon + the Lv.6 partner DNA digivolve into the hand card. Proves the tightened
    // `mode_c_available` still offers mode (c) when a legal pairing exists.
    // Mode (b), Q1740: "without paying the cost" waives the payment, not the requirements. A
    // [Garurumon] hand card whose only line wants a RED Lv.3 refuses the green Lv.3 source, so
    // mode (b) is not offered at all.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        // A plain black Lv.5 — it meets exactly ONE of BlitzGreymon's lines (black Lv.5 for 4).
        static BLACK5: CardDef = CardDef {
            number: "T-BK5",
            name: "Black5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static GREEN3: CardDef = CardDef {
            number: "T-GN3",
            name: "Green3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static GARURU_RED_LINE: CardDef = CardDef {
            number: "T-GRR",
            name: "ガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLACK5, &GREEN3, &GARURU_RED_LINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BK5"])); // the digivolve target
        g.players[0].battle.push(inst(2, &["T-GN3"])); // the mode (b) source
        g.players[0].hand = vec!["EX4-051".into(), "T-GRR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut asked = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    asked += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    asked += 1;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(asked, 0, "no mode is available → nothing is asked");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-GN3".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-GRR"),
            "the card stayed in hand"
        );
        // 10 − 4 (BlitzGreymon's black Lv.5 line) and nothing more.
        assert_eq!(c.memory, 6, "the mode (b) digivolution was not paid for");
    }

    #[test]
    fn digivolve_from_metalgreymon_mode_c_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &DNA_JOGRESS, &PARTNER6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MG"])); // digivolve target → BlitzGreymon (Lv.6)
        g.players[0].battle.push(inst(2, &["T-P6"])); // Lv.6 partner for the DNA pair
        g.players[0].hand = vec!["EX4-051".into(), "T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // digivolve + DNA draws
        // No opponent Digimon → mode (a) unavailable; T-DNA is not a [Garurumon] → mode (b) unavailable.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The one DNA window: the hand DNA card + the digivolved host + the partner.
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-DNA",
                    &["EX4-051", "T-P6"],
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "partner merged by the DNA digivolve"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNA")),
            "BlitzGreymon + partner DNA digivolved into the hand card"
        );
    }

    // Test 3 (pass-2 review): mode (c) NEGATIVE guard. A DNA-capable hand card (T-DNA, two
    // Lv.6 sources) AND another friendly Digimon (T-FILL, Lv.3) both exist — so the OLD loose check
    // (`has_other && has_dna_hand`) would offer mode (c) — but there is NO legal §8-2 pairing
    // (BlitzGreymon Lv.6 + a Lv.3 partner can't satisfy two Lv.6 slots). The board is set so ONLY
    // mode (c) could otherwise apply (no opponent Digimon → no mode a; T-DNA is not a [Garurumon] →
    // no mode b). The tightened `Reader::can_dna_digivolve` filters mode (c) out, so the [When
    // Digivolving] ends with NO decision. Under the loose check mode (c) auto-resolves and raises the
    // DNA hand-card `ChooseCards` pick — the revert-sensitive difference this test asserts on.
    #[test]
    fn mode_c_not_offered_when_no_legal_dna_pairing() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &DNA_JOGRESS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MG"])); // digivolve target → BlitzGreymon (Lv.6)
        g.players[0].battle.push(inst(2, &["T-FILL"])); // the other friendly Digimon — Lv.3, no legal pair
        g.players[0].hand = vec!["EX4-051".into(), "T-DNA".into()]; // T-DNA needs two Lv.6 sources
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw
        // No opponent Digimon → mode (a) unavailable; T-DNA is not a [Garurumon] → mode (b) unavailable.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_choose_cards = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Only mode (c) raises the grouped DNA window here (single window).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    saw_choose_cards = true;
                    e.answer_choice(dna_grouped_answer(&options, &groups, "T-DNA", &[]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_choose_cards,
            "mode (c) must NOT be offered — no legal §8-2 DNA pairing (fix: Reader::can_dna_digivolve)"
        );
        // Board sanity: the [When Digivolving] no-oped (no DNA digivolve happened).
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other friendly Digimon was not consumed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DNA"),
            "the DNA hand card stayed in hand"
        );
    }
}
