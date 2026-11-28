//! EX4-049 CresGarurumon（クーレスガルルモン） — Black/Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, [Beast Knight],
//! Data.
//! Digivolve: Black/Blue Lv.5: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Special Digivolution Condition: [Digivolve] 3 from [WereGarurumon].
//! Effect: [When Digivolving] Activate 1 of the effects below.
//!   ・Choose any number of your opponent's Digimon so that their play cost total is up to 6 and
//!     return them to the bottom of the deck.
//!   ・1 of your other Digimon digivolves into a level 6 or lower Digimon card with [Greymon] in its
//!     name in your hand without paying the cost.
//!   ・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand
//!     for the cost.
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Omnimon] in its name, return 1 of
//!            your opponent's level 5 or lower Digimon to the bottom of its owner's deck.
//! Security: (none)

use crate::card_query::catalog::ex4_049 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_049::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_049::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex4_049::MODE_PROMPT;
// Mode labels matching the card's three bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex4_049::INHERITED_RETURN;
use crate::decision::prompt::catalog::ex4_049::MODE_A_LABEL;
use crate::decision::prompt::catalog::ex4_049::MODE_A_PICK;
use crate::decision::prompt::catalog::ex4_049::MODE_B_LABEL;
use crate::decision::prompt::catalog::ex4_049::MODE_B_SOURCE;
use crate::decision::prompt::catalog::ex4_049::MODE_B_TARGET;
use crate::decision::prompt::catalog::ex4_049::MODE_C_LABEL;
use crate::decision::prompt::catalog::ex4_049::MODE_C_SET;

fn greymon_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(6)
        && query::NAME_CONTAINS_GREYMON.matches(&d)
}

fn dna_capable(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && !d.dna().is_empty()
}

/// The hand slots `source` may digivolve into: a Lv.≤6 [Greymon]-named Digimon card whose printed
/// line accepts it (free is not a requirement waiver).
fn mode_b_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex4_049::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| greymon_le6(d),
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

fn mode_a(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let picks = ctx.pick_from_iids_sum_capped_play_cost_prompt(opps, 6, &MODE_A_PICK)?;
    let ops: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: picks,
        top: false,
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
        requirements: crate::effect_evolution::catalog::ex4_049::RESPECT.mode(),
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
        DnaSourceSlots::SlotsMin0 {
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
    match ctx.pick_mode_prompt(&[&MODE_A_LABEL, &MODE_B_LABEL, &MODE_C_LABEL], &MODE_PROMPT)? {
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
    let opps = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &INHERITED_RETURN)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-049",
    name: "クーレスガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Data,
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
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from [WereGarurumon].
        DigivolveReq {
            cost: 3,
            name_exact: Some("ワーガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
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
                "[When Attacking][Once Per Turn] If this Digimon has [Omnimon] in its name, return 1 of your opponent's level 5 or lower Digimon to the bottom of its owner's deck.",
                "【アタック時】[ターンに1回]このデジモンが名称に「オメガモン」を含むなら、Lv.5以下の相手のデジモン1体をデッキの下に戻す。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「奧米加獸」，將對方1隻Lv.5以下的數碼寶貝放回卡組下面。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“奥米加兽”，则将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。",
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
                "[When Digivolving] Activate 1 of the effects below. ・Choose any number of your opponent's Digimon so that their play cost total is up to 6 and return them to the bottom of the deck. ・1 of your other Digimon digivolves into a level 6 or lower Digimon card with [Greymon] in its name in your hand without paying the cost. ・This Digimon and one of your other Digimon may DNA digivolve into a Digimon card in your hand for the cost.",
                "【進化時】以下の効果から1つを発揮する。・登場コスト合計6まで相手のデジモンを選び、選んだデジモン全てをデッキの下に戻す。・他の自分のデジモン1体を手札の名称に「グレイモン」を含むLv.6以下のデジモンカードにコストを支払わずに進化させる。・このデジモンと他の自分のデジモンで手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【進化時】發揮以下其中1種効果。・選擇對方的數碼寶貝全數合計在登場消耗值6以內，並將選擇的數碼寶貝全數放回卡組下面。・我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「暴龍獸」Lv.6以下的數碼寶貝卡。・使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【进化时】选择以下的1个效果发动。\n・选择对方登场费用合计最多为6的数码宝贝，将所有被选中的数码宝贝放回到其卡组最下方。\n・不支付费用将我方另1只数码宝贝进化成手牌中的名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌。\n・可以支付费用将此数码宝贝和我方另1只数码宝贝合步进化成手牌中的数码宝贝卡牌。",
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

    static WEREGARURUMON: CardDef = CardDef {
        number: "T-WERE",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALLOPP: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand DNA card whose [DNA Digivolve] pair = two Lv.6 sources (cost 0): CresGarurumon (Lv.6) +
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
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // SDC "[Digivolve] 3 from [WereGarurumon]" + mode (a) only available (a small opp Digimon):
    // digivolve CresGarurumon and return the cost-3 opponent Digimon to the deck bottom.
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

    // Inherited [When Attacking] (effect index 1): an [Omnimon] carrier attacking returns 1 of the
    // opponent's ≤Lv.5 Digimon to the bottom of their deck.
    #[test]
    fn inherited_omnimon_attack_returns_le_lv5() {
        let reg = Registry::new(vec![&CARD, &WEREGARURUMON, &OMNI, &SECFILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX4-049", "T-OMNI"])); // the carrier wearing the box
        g.players[1].battle.push(inst(10, &["T-WERE"])); // Lv.5 — a valid target
        g.players[1].security = vec![SecCard::down("T-SECF".into())];
        g.players[1].deck = vec!["T-SECF".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.5 opponent left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-WERE"),
            "…to the BOTTOM of their deck"
        );
    }

    #[test]
    fn digivolve_from_weregarurumon_mode_a_returns_opponent() {
        let reg = Registry::new(vec![&CARD, &WEREGARURUMON, &SMALLOPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-WERE"])); // the digivolve target
        g.players[0].hand = vec!["EX4-049".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-SML"])); // cost 3 opponent
        g.players[1].deck = vec!["T-FILL".into()];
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
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon was returned"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-SML"),
            "returned to the deck bottom"
        );
    }

    // Mode (b), Q1740: "without paying the cost" waives the payment, not the requirements. A
    // [Greymon] hand card whose only line wants a GREEN Lv.3 refuses the red Lv.3 source, so mode
    // (b) is not offered at all.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        // A plain blue Lv.5 — it meets exactly ONE of CresGarurumon's lines (blue Lv.5 for 4).
        static BLUE5: CardDef = CardDef {
            number: "T-BL5",
            name: "Blue5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static RED3: CardDef = CardDef {
            number: "T-RD3",
            name: "Red3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static GREYMON_GREEN_LINE: CardDef = CardDef {
            number: "T-GRG",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE5, &RED3, &GREYMON_GREEN_LINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BL5"])); // the digivolve target
        g.players[0].battle.push(inst(2, &["T-RD3"])); // the mode (b) source
        g.players[0].hand = vec!["EX4-049".into(), "T-GRG".into()];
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
                _ => e.answer_choice(Answer::Number(0)),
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
            Some(vec!["T-RD3".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-GRG"),
            "the card stayed in hand"
        );
        // 10 − 4 (CresGarurumon's blue Lv.5 line) and nothing more.
        assert_eq!(c.memory, 6, "the mode (b) digivolution was not paid for");
    }

    // A legal DNA pair still resolves after choosing printed mode C.
    #[test]
    fn digivolve_from_weregarurumon_mode_c_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &WEREGARURUMON, &DNA_JOGRESS, &PARTNER6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-WERE"])); // digivolve target → CresGarurumon (Lv.6)
        g.players[0].battle.push(inst(2, &["T-P6"])); // Lv.6 partner for the DNA pair
        g.players[0].hand = vec!["EX4-049".into(), "T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // digivolve + DNA draws
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut selected_mode_c = false;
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
                    &["EX4-049", "T-P6"],
                )),
                DecisionKind::ChooseMode { .. } => {
                    let choice = if e.decision().is_some_and(|decision| {
                        decision.prompt.label.as_ref() == Some(MODE_PROMPT.text())
                    }) {
                        selected_mode_c = true;
                        2
                    } else {
                        0
                    };
                    e.answer_choice(Answer::Number(choice))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            selected_mode_c,
            "the printed DNA mode was actually selected"
        );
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
            "CresGarurumon + partner DNA digivolved into the hand card"
        );
    }

    // Choosing mode C with no legal pair opens no material-selection window.
    #[test]
    fn mode_c_without_legal_pairing_has_no_material_window() {
        let reg = Registry::new(vec![&CARD, &WEREGARURUMON, &DNA_JOGRESS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-WERE"])); // digivolve target → CresGarurumon (Lv.6)
        g.players[0].battle.push(inst(2, &["T-FILL"])); // the other friendly Digimon — Lv.3, no legal pair
        g.players[0].hand = vec!["EX4-049".into(), "T-DNA".into()]; // T-DNA needs two Lv.6 sources
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_choose_cards = false;
        let mut selected_mode_c = false;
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
                DecisionKind::ChooseMode { .. } => {
                    let choice = if e.decision().is_some_and(|decision| {
                        decision.prompt.label.as_ref() == Some(MODE_PROMPT.text())
                    }) {
                        selected_mode_c = true;
                        2
                    } else {
                        0
                    };
                    e.answer_choice(Answer::Number(choice))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            selected_mode_c,
            "the printed DNA mode was actually selected"
        );
        assert!(
            !saw_choose_cards,
            "the material window must not be offered without a legal DNA pairing"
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

    #[test]
    fn native_mode_c_dna_can_be_declined() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["ST2-09".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["EX4-051".into()]));

            game.players[player].hand = vec!["EX4-049".into(), "EX4-060".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            if matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseMode { .. })
            ) {
                assert_eq!(
                    engine.answer_choice(Answer::Number(2)),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseGrouped { .. })
            ));
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![])),
                StepResult::Idle
            );
            let state = engine.committed();
            assert_eq!(state.players[player].battle.len(), 2);
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "EX4-060")
            );
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .is_some_and(|instance| instance
                        .stack_top()
                        .is_some_and(|card| card == "EX4-049"))
            );
        }
    }

    #[test]
    fn empty_return_mode_does_not_force_another_evolution() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in &mut game.players {
                seat.deck = vec!["ST1-03".into(); 12];
                seat.security = vec![SecCard::down("ST1-03".into()); 2];
            }
            game.players[player].battle = vec![
                Instance::new(1, vec!["ST2-09".into()]),
                Instance::new(2, vec!["ST1-03".into()]),
            ];
            game.players[player].hand = vec!["EX4-049".into(), "ST1-07".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(engine.decision().map(|decision| decision.kind.selection_kind()),
            Some(DecisionKind::ChooseMode { labels, .. }) if labels.len() == 3)
            );
            assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
            let state = engine.committed();
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "ST1-07")
            );
            assert_eq!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 2)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some("ST1-03")
            );
            assert_eq!(crate::memory_from(state, player), 6);
        }
    }
}
