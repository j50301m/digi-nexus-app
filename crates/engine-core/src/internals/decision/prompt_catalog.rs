// Authored prompt data. Each declaration defines both the usable handle and its audit record.
macro_rules! prompts {
    ($($module:ident($owner:literal) { $($name:ident: $kind:ident $([$ordering:ident])? ($en:expr, $ja:expr, $hant:expr, $hans:expr $(,)?)),* $(,)? })*) => {
        $(pub(crate) mod $module {
            $(pub(crate) static $name: super::super::$kind =
                super::super::$kind::declared($owner, concat!(stringify!($module), "::", stringify!($name)),
                    {
                        const _: () = assert!(!$en.is_empty() && !$ja.is_empty() && !$hant.is_empty() && !$hans.is_empty(), "authored prompts require all four languages");
                        crate::PromptText::new($en, $ja, $hant, $hans)
                    })$(.$ordering())?;)*
        })*
        pub(super) static ALL: &[super::PromptDeclaration] = &[
            $($(super::PromptDeclaration { owner: $owner, key: concat!(stringify!($module), "::", stringify!($name)), kind: super::$kind::KIND, prompt: $module::$name.prompt() },)*)*
        ];
    };
}
include!(concat!(env!("OUT_DIR"), "/prompts_catalog_data.rs"));

#[cfg(test)]
#[test]
fn payment_prompts_name_the_resource_action_in_all_languages() {
    for (prompt, expected) in [
        (
            &p_214::COST,
            [
                "Choose 2 same-level digivolution cards to trash.",
                "破棄する、Lv.の同じ進化元カード2枚を選ぶ。",
                "選擇要廢除的2張相同Lv.的進化元卡。",
                "选择要丢弃的2张Lv.数值相同的进化源卡牌。",
            ],
        ),
        (
            &p_225::TARGET,
            [
                "Choose 1 of your level 4 or higher Digimon with the [CS] trait to place its top stacked card as its bottom digivolution card",
                "重ねられているカードを上から1枚進化元の下に置く、特徴に「CS」を持つLv.4以上の自分のデジモン1体を選ぶ",
                "選擇我方1隻擁有「CS」特徵Lv.4以上的數碼寶貝，將其最上面的1張卡片放置在其進化元最下面",
                "选择我方1只拥有“CS”特征且Lv.4或更高等级的数码宝贝，将其最上方的1张卡牌置于其进化源最下方",
            ],
        ),
        (
            &p_249::PICK,
            [
                "Choose 1 [Hybrid] trait card from your hand or trash to place under the chosen Digimon or Tamer.",
                "デジモンかテイマーの下に置く、自分の手札かトラッシュの特徴「ハイブリッド体」を持つカード1枚を選ぶ。",
                "選擇要放置在數碼寶貝或馴獸師下面的我方手牌或廢卡區1張擁有「混合體」特徵的卡片。",
                "选择要置于数码宝贝或驯兽师下方的我方手牌或废弃区1张拥有“混合体”特征的卡牌。",
            ],
        ),
        (
            &p_249::HOST,
            [
                "Choose this Digimon or 1 of your Tamers with inherited effects to place the chosen [Hybrid] trait card under.",
                "選んだ「ハイブリッド体」のカードを下に置く、このデジモンか進化元効果を持つ自分のテイマー1体を選ぶ。",
                "選擇此數碼寶貝或我方1隻持有進化元效果的馴獸師，將已選的「混合體」特徵卡片放置在其下面。",
                "选择此数码宝贝或我方1只拥有进化源效果的驯兽师，将已选的“混合体”特征卡牌置于其下方。",
            ],
        ),
    ] {
        let text = prompt.text();
        for (actual, expected) in [
            text.en.as_ref(),
            text.ja.as_ref(),
            text.zh_hant.as_ref(),
            text.zh_hans.as_ref(),
        ]
        .into_iter()
        .zip(expected)
        {
            assert_eq!(actual, expected);
        }
    }
}
