//! ST19-13 ShinMonzaemon（しんもんざえモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, [Puppet], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Monzaemon]/[Numemon] in name: Cost 3
//!         ＜Armor Purge＞ (When this Digimon would be deleted, by trashing this Digimon's top stacked
//!         card, it isn't deleted.)
//!         [On Play] [When Digivolving] By placing 1 level 5 or lower card with [Numemon] in its name
//!         or the [Puppet] trait from your trash as this Digimon's bottom digivolution card,
//!         ＜Recovery +1 (Deck)＞. (Place the top card of your deck as your top security card.)
//!
//! - digivolve: printed Yellow Lv.5 cost 4 + special name-conditional lines Lv.5 w/[Monzaemon]/
//!   [Numemon]: cost 3 (cheaper).
//!
//! - properties: ＜Armor Purge＞ (§16-19) printed icon.
//!
//! References: §15-7.

use crate::card_query::catalog::st19_13 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_13::GATE;
use crate::decision::prompt::catalog::st19_13::PICK;

fn numemon_or_puppet_le5(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|lv| lv <= 5)
        && (query::NAME_CONTAINS_NUMEMON.matches(&d)
            || crate::card_query::catalog::st19_13::TRAIT_EXACT_1.matches(&d))
}

// [On Play] [When Digivolving] By placing 1 [Numemon]/[Puppet] Lv≤5 from trash as the bottom
// digivolution card, ＜Recovery +1 (Deck)＞.
const PLACE_THEN_RECOVER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_host) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: numemon_or_puppet_le5,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: p,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST19-13",
    name: "しんもんざえモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition]: Lv.5 w/[Monzaemon] or [Numemon] in name, cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("もんざえモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ヌメモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] By placing 1 level 5 or lower card with [Numemon] in its name or the [Puppet] trait from your trash as this Digimon's bottom digivolution card, ＜Recovery +1 (Deck)＞. (Place the top card of your deck as your top security card.)",
            "【登場時】【進化時】自分のトラッシュから、名称に「ヌメモン」を含むか特徴に「パペット型」を持つLv.5以下のカード1枚をこのデジモンの進化元の下に置くことで、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
            "【登場時】【進化時】從我方廢卡區中，將1張名稱包含「鼻涕獸」或擁有「玩偶型」特徵Lv.5以下的卡片放置在此數碼寶貝的進化元最下面，《復活+1《卡組》》（從我方卡組最上面將1張卡片放置在安全區上面）。",
            "【登场时】【进化时】可从我方的废弃区中，将1张名称中包含“鼻涕兽”或拥有“玩偶型”特征且等级不高于Lv.5的卡牌置于此数码宝贝的进化源最下方，并《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_RECOVER_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_RECOVER_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Numemon]-named source for the special digivolve + trash candidate. GREEN (off-colour)
    // so ONLY the colour-agnostic special line `Lv.5 w/[Numemon]: Cost 3` matches — not the printed
    // Yellow line — so the digivolve takes that one line with no line-choice prompt (and it exercises
    // the off-colour [Special Digivolution Condition] path).
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a Lv.5 into ShinMonzaemon, opt into the cost → place a [Numemon]
    // from trash as the bottom digivolution card, then ＜Recovery +1 (Deck)＞ (+1 security).
    #[test]
    fn when_digivolving_places_trash_card_and_recovers() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-L5"])];
        g.players[0].hand = vec!["ST19-13".into()];
        g.players[0].trash = vec!["T-L5".into()]; // a Lv.5 [Numemon] to place under
        g.players[0].deck = vec!["T-L5".into(), "T-L5".into()]; // for the recovery
        let sec_before = g.players[0].security.len();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let shin = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("ST19-13"))
            .expect("ShinMonzaemon on the field");
        // Stack bottom is the placed [Numemon] (the digivolve source T-L5 sits above it).
        assert_eq!(
            shin.stack_bottom().map(|x| x.as_str()),
            Some("T-L5"),
            "placed at the bottom"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1 (Deck)＞ added a security card"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the placed card left the trash"
        );
    }

    // box #0 [On Play] (real drive): the same §15-7 "by placing 1 trash card as the bottom
    // digivolution card" cost, reached by playing ShinMonzaemon from hand.
    #[test]
    fn on_play_places_trash_card_and_recovers() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12; // play cost 12
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-13".into()];
        g.players[0].trash = vec!["T-L5".into()]; // a Lv.5 [Numemon] to place under
        g.players[0].deck = vec!["T-L5".into(), "T-L5".into()]; // for the recovery
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let shin = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("ST19-13"))
            .expect("ShinMonzaemon on the field");
        assert_eq!(
            shin.stack_bottom().map(|x| x.as_str()),
            Some("T-L5"),
            "the trash card was placed as the BOTTOM digivolution card"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1 (Deck)＞ added a security card"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the placed card left the trash"
        );
    }
}
