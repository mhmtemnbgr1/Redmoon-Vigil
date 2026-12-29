//! Kahramanların kendi hikâyeleri (HEROES sırasıyla: Avcı, Büyücü, Şövalye, Rahip, Çağırıcı).
//!
//! Her metin `[Türkçe, İngilizce]` çiftidir. Geçmiş (`prologue`) kahramanla ilk koşudan önce
//! anlatılır; bölüme girerken, bölümü bitirince ve düşünce birer satır daha gelir.

/// Geçmişin bir sahnesi
pub struct Page {
    pub title: [&'static str; 2],
    pub text: [&'static str; 2],
}

pub struct Tale {
    pub name: &'static str,
    /// Kahraman kartında adın yanındaki tek satır
    pub tag: [&'static str; 2],
    pub prologue: [Page; 3],
    /// Bölüme girerken (bölüm sırasıyla)
    pub arrive: [[&'static str; 2]; 3],
    /// Bölüm bossu yenilince
    pub victory: [[&'static str; 2]; 3],
    /// Ölünce
    pub fallen: [&'static str; 2],
}

/// Seçili dildeki metin
pub fn pick(pair: [&'static str; 2]) -> &'static str {
    crate::lang::t(pair[0], pair[1])
}

pub fn tale(hero: usize) -> &'static Tale {
    &TALES[hero.min(TALES.len() - 1)]
}

pub const TALES: [Tale; 5] = [
    Tale {
        name: "Demir",
        tag: ["tahta kuşları saklayan avcı", "the hunter who keeps wooden birds"],
        prologue: [
            Page {
                title: ["Tahta Kuşlar", "Wooden Birds"],
                text: [
                    "Demir'in bir kız kardeşi vardı: Elif. Anneleri öldüğünden beri ona hem ağabey hem baba oldu.\nHer akşam tahtadan bir kuş yontardı; Elif kuşları pencereye dizerdi.",
                    "Demir had a little sister, Elif. Since their mother died he had been brother and father to her.\nEvery evening he carved a wooden bird, and Elif lined them up on the windowsill.",
                ],
            },
            Page {
                title: ["Kızıl Gece", "The Red Night"],
                text: [
                    "Ayın kızardığı gece Demir bir kurdun izini sürüyordu.\nDöndüğünde kapı açıktı, çorba hâlâ sıcaktı. Pencerede yedi kuş duruyordu. Sekizincisi yoktu.",
                    "The night the moon turned red, Demir was out tracking a wolf.\nHe came home to an open door and soup still warm. Seven birds stood on the sill. The eighth was gone.",
                ],
            },
            Page {
                title: ["Tek Ok", "A Single Arrow"],
                text: [
                    "Ormanda solgun bir gölge Elif'in sesiyle \"Ağabey\" dedi. Yayı korkusundan hızlı davrandı.\nGölge düşerken avucundan sekizinci kuş yuvarlandı. O günden beri hiçbir oku ıskalamadı.",
                    "In the forest a pale shape said \"Brother\" in Elif's voice. His bow was faster than his fear.\nAs it fell, the eighth bird rolled from its hand. He has not missed a shot since.",
                ],
            },
        ],
        arrive: [
            ["Bu ağaçların altında ona iz sürmeyi öğretmiştim.", "I taught her to read tracks under these trees."],
            ["Elif'e bir mezar kazdım. İçi hâlâ boş.", "I dug Elif a grave. It is still empty."],
            ["Bu laneti kim başlattıysa, sekizinci kuşun hesabını verecek.", "Whoever began this curse will answer for the eighth bird."],
        ],
        victory: [
            ["Lord küle döndü. Elif geri gelmedi. Demir yayını indirmedi.", "The Lord is ash. Elif did not come back. Demir did not lower his bow."],
            [
                "Lich'in asası kırılırken bir çocuk sesi \"teşekkür ederim\" dedi. Belki de rüzgârdı.",
                "As the Lich's staff broke, a child's voice said \"thank you\". Perhaps it was the wind.",
            ],
            [
                "Şafakta Demir sekizinci kuşu diğerlerinin yanına koydu. O sabah ilk kez ağladı.",
                "At dawn Demir set the eighth bird beside the others. That morning he wept for the first time.",
            ],
        ],
        fallen: ["Demir düşerken avucunda hâlâ küçük tahta kuş vardı.", "When Demir fell, the little wooden bird was still in his hand."],
    },
    Tale {
        name: "Orhun",
        tag: ["bir sırrı olan yaşlı büyücü", "an old mage with a secret"],
        prologue: [
            Page {
                title: ["Nevin", "Nevin"],
                text: [
                    "Orhun diyarın en bilge büyücüsüydü. Bütün kitapları okumuştu,\nama karısı Nevin'in öksürüğünü dindirecek tek bir satır bulamadı.",
                    "Orhun was the wisest mage in the land. He had read every book,\nyet found not a single line that could quiet his wife Nevin's cough.",
                ],
            },
            Page {
                title: ["Mühür", "The Seal"],
                text: [
                    "Son umudu yüz yıllık mührün altındaydı: ölümü yenen kan.\nHerkes uyurken mührü kendi elleriyle kırdı. O gece ay kızardı.",
                    "His last hope lay under a hundred-year seal: blood that conquers death.\nWhile all slept, he broke it with his own hands. That night the moon turned red.",
                ],
            },
            Page {
                title: ["Geç Kalan Deva", "Too Late"],
                text: [
                    "Eve koştuğunda Nevin gözlerini yummuştu. Son sözü \"Gel de yanımda otur\" olmuş; o ise kitap başındaymış.\nVampir Lordu'nu kimin uyandırdığını Orhun'dan başka kimse bilmiyor.",
                    "By the time he ran home, Nevin had closed her eyes. Her last words were \"Come sit with me\"; he had been at his books.\nNo one but Orhun knows who woke the Vampire Lord.",
                ],
            },
        ],
        arrive: [
            ["Nevin bu ormandan ot toplardı. Şimdi ağaçlar \"sen yaptın\" diye fısıldıyor.", "Nevin gathered herbs in this forest. Now the trees whisper \"you did this\"."],
            ["Nevin burada yatıyor. Onu da uyandırdılarsa, beni affetme Nevin.", "Nevin lies here. If they woke her too, do not forgive me."],
            ["Mührü kırdığım yer burası. Bu sefer kapatmaya geldim.", "This is where I broke the seal. This time I have come to close it."],
        ],
        victory: [
            [
                "Uyandırdığım şeyi öldürdüm. Onun yüzünden ölenleri geri veremedim.",
                "I killed what I woke. I could not give back those it took.",
            ],
            [
                "Nevin'in mezarına dokunulmamıştı. Yaşlı büyücü yanına oturdu; uzun uzun, onun istediği gibi.",
                "Nevin's grave was untouched. The old mage sat beside it for a long, long time, as she had asked.",
            ],
            [
                "Orhun mührü kendi ömrüyle yeniden ördü. Son gördüğü şey, Nevin'in bahçesinde açan ilk çiçekti.",
                "Orhun wove the seal again with his own years. The last thing he saw was the first bloom in Nevin's garden.",
            ],
        ],
        fallen: ["\"Bekle beni Nevin,\" dedi yaşlı büyücü. \"Bu kez geç kalmayacağım.\"", "\"Wait for me, Nevin,\" said the old mage. \"This time I will not be late.\""],
    },
    Tale {
        name: "Aras",
        tag: ["kapıyı kapatan şövalye", "the knight who shut the gate"],
        prologue: [
            Page {
                title: ["Kapı Bekçisi", "Keeper of the Gate"],
                text: [
                    "Aras on iki yıl kale kapısını bekledi. Karısını doğumda yitirmişti;\noğlu Can her akşam surların dibinden ona tahta kılıcını sallardı.",
                    "For twelve years Aras kept the castle gate. He had lost his wife in childbirth;\nevery evening his son Can waved a wooden sword at him from below the wall.",
                ],
            },
            Page {
                title: ["Emir", "The Order"],
                text: [
                    "Sürüler göründüğünde bey bağırdı: \"Kapıyı kapat!\"\nDışarıda hâlâ insanlar vardı. Annesi ve oğlu da. Aras emre uydu.",
                    "When the horde appeared, his lord shouted: \"Shut the gate!\"\nPeople were still outside. His mother and his son among them. Aras obeyed.",
                ],
            },
            Page {
                title: ["Sabaha Kadar", "Until Morning"],
                text: [
                    "Bütün gece kapıya vurdular. Aras sırtını demire yasladı ve açmadı.\nSabah vuruşlar sustu. Eşikte yalnız bir tahta kılıç kalmıştı.",
                    "All night they beat upon the gate. Aras leaned his back against the iron and did not open it.\nBy morning the knocking stopped. Only a wooden sword lay on the threshold.",
                ],
            },
        ],
        arrive: [
            ["Bir daha hiçbir emir bir çocukla arama girmeyecek.", "No order will ever again stand between me and a child."],
            ["Onları gömemedim. Yürüyorlarsa, bu kez karşılarına çıkacağım.", "I never buried them. If they walk, this time I will go out to meet them."],
            ["Geri adım atmayacağım. Bir kez attım, bir ömür yetti.", "I will not step back. I did it once, and once was a lifetime."],
        ],
        victory: [
            ["Lord düştü. Aras zırhını çıkarmadı; o gecenin soğuğu hâlâ içindeydi.", "The Lord fell. Aras did not take off his armour; that night's cold was still in him."],
            [
                "Küçük bir el tahta kılıca dokundu, sonra huzurla toprağa döndü. Aras diz çöktü, kalkamadı.",
                "A small hand touched the wooden sword, then returned to the earth in peace. Aras knelt and could not rise.",
            ],
            [
                "Şafakta Aras kaleye döndü ve büyük kapıyı ardına kadar açtı. Bir daha hiç kapatılmadı.",
                "At dawn Aras returned and threw the great gate open. It was never shut again.",
            ],
        ],
        fallen: ["Aras son nefesinde bile sırtını dönmedi.", "Even with his last breath, Aras did not turn his back."],
    },
    Tale {
        name: "Selim",
        tag: ["on yedi mum yakacak rahip", "the priest who owes seventeen candles"],
        prologue: [
            Page {
                title: ["On Yedi Yatak", "Seventeen Beds"],
                text: [
                    "Selim'in küçük bir yetimhanesi vardı: on yedi yatak, on yedi çocuk.\nKaranlıktan korktuklarında aynı şeyi söylerdi: \"Mum yandıkça size bir şey olmaz.\"",
                    "Selim ran a small orphanage: seventeen beds, seventeen children.\nWhen they feared the dark he always said, \"While the candle burns, nothing can harm you.\"",
                ],
            },
            Page {
                title: ["Nöbet", "The Vigil"],
                text: [
                    "Kızıl gecede bir mum yaktı ve başlarında nöbet tuttu.\nÜç gündür uyumamıştı. Gözleri yalnız bir anlığına kapandı.",
                    "On the red night he lit a candle and kept watch over them.\nHe had not slept in three days. His eyes closed for only a moment.",
                ],
            },
            Page {
                title: ["Sönen Işık", "The Light Goes Out"],
                text: [
                    "Uyandığında mum sönmüş, pencere açıktı. On yedi yatak boştu.\nSelim o mumun dibini hâlâ cebinde taşıyor.",
                    "He woke to a dead candle and an open window. Seventeen beds were empty.\nSelim still carries the stub of that candle in his pocket.",
                ],
            },
        ],
        arrive: [
            ["Çocuklar bu patikada saklambaç oynardı. Sesleniyorum, kimse sobelemiyor.", "The children played hide and seek on this path. I call, and no one answers."],
            ["Burada küçük mezarlar arıyorum. Bulmaktan korkuyorum.", "I am looking for small graves here. I am afraid of finding them."],
            ["Işığı en dibe indireceğim. Bu kez uyumayacağım.", "I will carry the light to the very bottom. This time I will not sleep."],
        ],
        victory: [
            ["Selim küllerin üstünde mumunu yaktı. Elleri titriyordu.", "Selim lit his candle over the ashes. His hands were shaking."],
            [
                "Lich düşünce on yedi solgun ışık yükseldi, bir an başının üstünde döndü. Sonra gittiler.",
                "When the Lich fell, seventeen pale lights rose and circled above him for a moment. Then they were gone.",
            ],
            [
                "Şafakta Selim on yedi mum yaktı. On sekizinciyi de, kendini affedebilmek için.",
                "At dawn Selim lit seventeen candles. And an eighteenth, so that he might forgive himself.",
            ],
        ],
        fallen: ["\"Mum yandıkça...\" dedi Selim. Cümlesini bitiremedi.", "\"While the candle burns...\" said Selim. He did not finish."],
    },
    Tale {
        name: "Umay",
        tag: ["kurdunu bırakamayan çağırıcı", "the summoner who cannot let her wolf go"],
        prologue: [
            Page {
                title: ["Boz", "Boz"],
                text: [
                    "Umay dağda koyun güderdi. Kışın ortasında yaralı bir kurt yavrusu buldu, adını Boz koydu.\nKöylüler \"Kurt kurttur\" dedi. Boz yedi yıl onun kapısında uyudu.",
                    "Umay herded sheep in the mountains. In midwinter she found a wounded wolf cub and named him Boz.\n\"A wolf is a wolf,\" the villagers said. For seven years Boz slept at her door.",
                ],
            },
            Page {
                title: ["Geçit", "The Pass"],
                text: [
                    "Ay kızardığında ölüler köye indi. Umay geçide koşarken düştü; Boz geri döndü.\nSabaha kadar tek başına dövüştü. Umay onun sesini dağın öbür yanından dinledi.",
                    "When the moon turned red, the dead came down on the village. Umay fell on the way to the pass; Boz turned back.\nHe fought alone until morning. Umay listened to him from the far side of the mountain.",
                ],
            },
            Page {
                title: ["Yasak Çağrı", "The Forbidden Call"],
                text: [
                    "Ninesi ona ruh çağırmayı öğretmiş, sonra da yasaklamıştı: \"Çağırdığın gelir. Gitmesine izin vermek sana düşer.\"\nUmay mezarın başında yine de seslendi. Karanlıkta iki soluk göz açıldı.",
                    "Her grandmother had taught her to call spirits, then forbidden it: \"What you call will come. Letting it go is your burden.\"\nAt the grave Umay called all the same. In the dark, two pale eyes opened.",
                ],
            },
        ],
        arrive: [
            ["Boz bu ormanın kokusunu hatırlıyor. Kulakları dikildi.", "Boz remembers the smell of this forest. His ears are up."],
            ["Burada herkes birini geri istiyor. Ben istedim ve oldu.", "Everyone here wants someone back. I asked, and it happened."],
            ["Aşağıda bir şey de ruhları çağırıyor. Ama onları hiç bırakmıyor.", "Something below calls spirits too. But it never lets them go."],
        ],
        victory: [
            [
                "Lord küle dönünce Boz ormana doğru birkaç adım attı. Umay adını söyledi, geri geldi.",
                "When the Lord turned to ash, Boz took a few steps toward the trees. Umay said his name, and he came back.",
            ],
            [
                "Lich düştü, tuttuğu ruhlar gökyüzüne yükseldi. Boz onları izledi. Umay ona bakamadı.",
                "The Lich fell and the souls it held rose into the sky. Boz watched them go. Umay could not look at him.",
            ],
            [
                "Şafakta Umay diz çöktü, alnını kurdun alnına koydu. \"Git artık,\" dedi. Boz gitti; ama önce kapısında bir kez daha uyudu.",
                "At dawn Umay knelt and laid her brow against the wolf's. \"You can go now,\" she said. Boz went, but first he slept at her door one last time.",
            ],
        ],
        fallen: ["Umay düştüğünde Boz başında bekledi. Bu kez çağıran oydu.", "When Umay fell, Boz stood over her. This time he was the one calling."],
    },
];
