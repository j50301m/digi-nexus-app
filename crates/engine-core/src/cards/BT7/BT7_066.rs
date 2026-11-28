//! BT7-066 AncientVolcanomon（エンシェントボルケーモン） — Black Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Mineral]/[Ten Warriors], Virus.
//! Digivolve: Black Lv.5: Cost 5.
//! Effect: [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. (Trash up to 3 cards
//!         from the top of one of your opponent's Digimon. If it has no digivolution cards, or
//!         becomes a level 3 Digimon, you can't trash any more cards.)
//!         [On Deletion] You may play 1 black level 4 or lower card with [Hybrid] in its traits from
//!         your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//! - `[When Digivolving]` ＜De-Digivolve 3＞ (§16-12): pick 1 opponent Digimon → `Op::DeDigivolve {
//!   max: 3 }` (the engine owns the §16-12 cap: stops at Lv.3 / no digivolution cards). Mandatory
//!   when any opponent Digimon exists (forced when one); skipped when none.
//! - `[On Deletion]`: "you may play 1 black Lv.≤4 [Hybrid]-trait card from your hand for free" — a
//!   gated play-from-hand (`common::play_one_card_from_zones_gated`, hand only): a labeled yes/no gate
//!   then the labeled card pick, played free (`Op::PlayCardFromZone { free: true }`). "[Hybrid] in its
//!   traits" reads the TRAIT string (§A7 rule-trait view), distinct from `Form::Hybrid`. No candidate
//!   ⇒ no offer.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_066::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt7_066::PLAY_GATE;

/// "a black level 4 or lower card with [Hybrid] in its traits" — the [On Deletion] play filter.
/// "[Hybrid] in its traits" = the TRAIT string (§A7), NOT `Form::Hybrid`.
fn black_hybrid_le4(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Black)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt7_066::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 3 }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], black_hybrid_le4, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-066",
    name: "エンシェントボルケーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_MINERAL,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. (Trash up to 3 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【進化時】相手のデジモン1体を≪退化3≫（相手のデジモンに重ねられたカードを、上から3枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
                "【進化時】將對方1隻數碼寶貝《退化3》（從最上面開始廢除對方至多3張疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法繼續廢除）。",
                "【进化时】将对方的1只数码宝贝《退化3》（丢弃重叠在对方数码宝贝最上方的最多3张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 black level 4 or lower card with [Hybrid] in its traits from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ黒のLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的黑色Lv.4以下卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的黑色卡牌。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A black Lv.4 [Hybrid]-trait card the [On Deletion] may play.
    static HYBRID4: CardDef = CardDef {
        number: "T-HY4",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // A 4-deep opponent stack to ＜De-Digivolve 3＞.
    static O1: CardDef = CardDef {
        number: "T-O1",
        name: "O1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static O2: CardDef = CardDef {
        number: "T-O2",
        name: "O2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static O3: CardDef = CardDef {
        number: "T-O3",
        name: "O3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static O4: CardDef = CardDef {
        number: "T-O4",
        name: "O4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] ＜De-Digivolve 3＞: a 4-deep opponent stack (Lv.6 top) loses 3 top cards,
    // stopping at the Lv.3 bottom (§16-12: can't reduce below Lv.3).
    #[test]
    fn when_digivolving_dedigivolves_three() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &O1, &O2, &O3, &O4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // Lv.5 black source
        g.players[0].hand = vec!["BT7-066".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        // Opponent stack bottom→top: O1(Lv3), O2, O3, O4(top Lv6).
        g.players[1]
            .battle
            .push(inst(10, &["T-O1", "T-O2", "T-O3", "T-O4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .expect("opp");
        // 3 trashed from the top (O4, O3, O2) → the Lv.3 bottom (O1) remains as the top.
        assert_eq!(
            opp.stack(),
            vec!["T-O1".to_string()],
            "＜De-Digivolve 3＞ down to the Lv.3 base"
        );
    }

    // [On Deletion]: play a black Lv.4 [Hybrid]-trait card from hand for free.
    #[test]
    fn on_deletion_plays_black_hybrid_le4() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &HYBRID4, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        // AncientVolcanomon (13000) attacks a suspended 15000 → loses, deleted.
        g.players[0].battle = vec![inst(1, &["BT7-066"], false)];
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)];
        g.players[0].hand = vec!["T-HY4".into()]; // the black Lv.4 Hybrid to play
        g.players[1].security = vec!["T-O1".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)), // yes to the play gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientVolcanomon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HY4")),
            "the black Lv.4 Hybrid was played for free"
        );
        assert_eq!(c.memory, 3, "played for free (no memory paid)");
    }
}
