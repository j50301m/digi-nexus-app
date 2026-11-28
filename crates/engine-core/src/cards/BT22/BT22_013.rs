//! BT22-013 WarGreymon（ウォーグレイモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / [Dragonkin]/[CS].
//! Digivolve: Red/Blue Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name or w/[CS] trait: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Nokia Shiramine], 1 of your [Agumon] digivolves into this card for a
//!     digivolution cost of 6, ignoring digivolution requirements.
//!   [When Digivolving] Activate 1 of the effects below:
//!     ・1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand, ignoring digivolution
//!       requirements and without paying the cost.
//!     ・Delete 1 of your opponent's Digimon with the lowest DP.
//! [Inherited] [When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, trash your
//!   opponent's top security card.
//! [Security] (none)

use crate::card_query::catalog::bt22_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_013::AGUMON_PICK;
use crate::decision::prompt::catalog::bt22_013::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt22_013::GABUMON_PICK;
use crate::decision::prompt::catalog::bt22_013::METALGARU_PICK;
use crate::decision::prompt::catalog::bt22_013::MODE_DELETE_LOWEST;
use crate::decision::prompt::catalog::bt22_013::MODE_GABUMON_EVOLVE;
use crate::decision::prompt::catalog::bt22_013::MODE_PROMPT;

fn is_agumon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_EXACT_AGUMON)
}
fn is_gabumon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_EXACT_GABUMON)
}
fn is_metalgarurumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_METALGARURUMON.matches(&d)
}

/// The controller's field Digimon matching `pred` (asked of the live top).
fn your_named(ctx: &Ctx, pred: fn(&FieldCard<'_>) -> bool) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| pred(&d)))
        .map(|i| i.iid())
        .collect()
}

/// "if you have [Nokia Shiramine]" — a [Nokia Shiramine] Tamer in play.
fn has_nokia(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_4))
    })
}

/// §15-8-4 condition: a [Nokia Shiramine] in play AND an [Agumon] in play.
fn can_activate_hand_main(ctx: &Ctx) -> bool {
    has_nokia(ctx) && !hand_main_sources(ctx).is_empty()
}

fn hand_main_sources(ctx: &Ctx) -> Vec<Iid> {
    let Some(index) = ctx.activating_hand_idx() else {
        return Vec::new();
    };
    your_named(ctx, is_agumon)
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt22_013::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&index)
        })
        .collect()
}

fn hand_main(ctx: &Ctx) -> RunResult {
    if !has_nokia(ctx) {
        return Ok(Outcome::Nothing);
    }
    let agumons = hand_main_sources(ctx);
    if agumons.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    let source = match agumons.as_slice() {
        [only] => only.clone(),
        _ => {
            let Some(s) = ctx
                .pick_from_iids_prompt(agumons, 1, 1, &AGUMON_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            s
        }
    };
    // "digivolves into this card for a digivolution cost of 6, ignoring digivolution requirements".
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        payment: Payment::Specified(6),
        requirements: crate::effect_evolution::catalog::bt22_013::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// mode 0: 1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand (free, ignore reqs).
fn gabumon_to_metalgarurumon(ctx: &Ctx) -> RunResult {
    let gabumons: Vec<_> = your_named(ctx, is_gabumon)
        .into_iter()
        .filter(|host| {
            !ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt22_013::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &is_metalgarurumon,
            )
            .is_empty()
        })
        .collect();
    if gabumons.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(gabumons, 0, 1, &GABUMON_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let hand_metal = ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt22_013::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_metalgarurumon,
    );
    let opts: Vec<CardId> = hand_metal
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &METALGARU_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = hand_metal.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        payment: Payment::WithoutPaying, // "without paying the cost", "ignoring digivolution requirements",
        requirements: crate::effect_evolution::catalog::bt22_013::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// mode 1: delete 1 opponent Digimon with the lowest effective DP (a tied minimum lets the player pick).
fn delete_lowest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    let lowest: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    match ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "Activate 1 of the effects below" — a labeled binary mode choice.
    if ctx.pick_mode_prompt(&[&MODE_GABUMON_EVOLVE, &MODE_DELETE_LOWEST], &MODE_PROMPT)? == 0 {
        gabumon_to_metalgarurumon(ctx)
    } else {
        delete_lowest(ctx)
    }
}

/// inherited `[When Attacking][Once Per Turn]`: if the carrier has [Omnimon] in its name, trash the
/// opponent's top security card.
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
    number: "BT22-013",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Omnimon] in its name, trash your opponent's top security card.",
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
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Nokia Shiramine], 1 of your [Agumon] digivolves into this card for a digivolution cost of 6, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「白峰ノキア」がいるなら、自分の「アグモン」1体をこのカードに進化条件を無視して進化コスト6で進化する。",
                "｛手牌｝【主要】若場上存在我方的「白峰諾奇雅」，我方1隻「亞古獸」可無視進化條件耗費進化消耗值6進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“白峰乃树爱”，则将我方的1只“亚古兽”无视进化条件且支付6费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Activate 1 of the effects below:・1 of your [Gabumon] may digivolve into [MetalGarurumon] in the hand, ignoring digivolution requirements and without paying the cost.・Delete 1 of your opponent's Digimon with the lowest DP.",
                "【進化時】以下の効果から1つを発揮する。・自分の「ガブモン」1体を手札の「メタルガルルモン」に進化条件を無視してコストを支払わずに進化できる。・最もDPの低い相手のデジモン1体を消滅させる。",
                "【進化時】發揮以下其中1種効果。・我方1隻「加布獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「鋼鐵加魯魯獸」。・消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】发动以下的1个效果。\n·可以将我方1只“加布兽”无视进化条件且不支付费用进化成手牌中的“钢铁加鲁鲁兽”。\n\n·消灭对方1只DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate_hand_main)),
            run: |ctx| hand_main(ctx),
        }),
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

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NOKIA: CardDef = CardDef {
        number: "T-NOK",
        name: "白峰ノキア",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GABUMON: CardDef = CardDef {
        number: "T-GAB",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static METALGARU: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLOW",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FHIGH",
        name: "FoeHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A plain Red Lv.5 source (matches ONLY the Red Lv.5 cost-4 line → no cost-line ChooseMode; the
    // only ChooseMode in the test is then the [When Digivolving] "activate 1 of the effects below").
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main]: with Nokia in play, an [Agumon] digivolves into WarGreymon for cost 6 (ignore reqs).
    #[test]
    fn hand_main_agumon_digivolves_into_wargreymon() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &NOKIA, &FOE_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // the [Agumon] source
        g.players[0].battle.push(inst(2, &["T-NOK"])); // [Nokia Shiramine]
        g.players[0].hand = vec!["BT22-013".into()]; // WarGreymon in hand
        g.players[0].deck = vec!["T-AGU".into()]; // §8-1-3 draw
        // Opponent Digimon so the [When Digivolving] delete-lowest branch has a target.
        g.players[1].battle.push(inst(10, &["T-FHIGH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // delete-lowest branch
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let agu = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            agu.stack_top().map(String::as_str),
            Some("BT22-013"),
            "Agumon digivolved into WarGreymon"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "cost 6 paid (8 → 2)");
    }

    // The instance's effective top card — its printed name carries "Omnimon" so the buried
    // WarGreymon's inherited [When Attacking] gate reads true (`ctx.name_contains` reads the
    // EFFECTIVE top-of-stack name, not the card that owns the box).
    static OMNI_TOP: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][Once Per Turn] (effect index 2): with "Omnimon" in the
    // instance's effective name, attacking trashes the opponent's top security card.
    #[test]
    fn inherited_when_attacking_trashes_security_if_omnimon() {
        let reg = Registry::new(vec![&CARD, &OMNI_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-013", "T-OMNI"])); // WarGreymon buried under Omnimon
        // 3 security cards: [When Attacking] trashes the (new) top, THEN the normal §13-1-8
        // security check consumes the next one — 1 remains (vs. 0 for a plain single-card check).
        g.players[1].security = vec!["T-OMNI".into(), "T-OMNI".into(), "T-OMNI".into()];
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
            "[When Attacking] trashed 1 extra security card on top of the normal check"
        );
    }

    // [When Digivolving] delete-lowest: the lowest-DP opponent Digimon is deleted.
    #[test]
    fn when_digivolving_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE_LOW, &FOE_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // a Lv.5 [CS] Greymon source
        g.players[0].hand = vec!["BT22-013".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FLOW"])); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-FHIGH"])); // 12000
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // delete-lowest
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the lowest-DP foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP foe survives"
        );
    }

    // [When Digivolving] mode 0: 1 of your [Gabumon] digivolves into [MetalGarurumon] in the hand
    // (free, ignoring requirements).
    #[test]
    fn when_digivolving_gabumon_to_metalgarurumon() {
        let reg = Registry::new(vec![&CARD, &SRC5, &GABUMON, &METALGARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // WarGreymon's Lv.5 source
        g.players[0].battle.push(inst(2, &["T-GAB"])); // the [Gabumon] (mode-0 source)
        g.players[0].hand = vec!["BT22-013".into(), "T-MG".into()]; // WarGreymon + MetalGarurumon
        g.players[0].deck = vec!["T-SRC5".into(); 3]; // §8-1-3 draws (both digivolves)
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // mode 0
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // MetalGarurumon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let gab = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("ガブモン");
        assert_eq!(
            gab.stack_top().map(String::as_str),
            Some("T-MG"),
            "the [Gabumon] digivolved into [MetalGarurumon] for free"
        );
    }

    #[test]
    fn native_gabumon_mode_can_be_declined_after_mode_choice() {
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
                .push(Instance::new(1, vec!["BT1-020".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["ST2-03".into()]));

            game.players[player].hand = vec!["BT22-013".into(), "ST2-11".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseMode { .. })
            ));
            assert_eq!(
                engine.answer_choice(Answer::Number(0)),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseDigimon { min: 0, max: 1, .. })
            ));
            assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            let state = engine.committed();
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 2)
                    .is_some_and(|instance| instance
                        .stack_top()
                        .is_some_and(|card| card == "ST2-03"))
            );
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "ST2-11")
            );
        }
    }
}
