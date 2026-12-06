# STEP 0 "Perplexity"
In the class when the prof first asked us what got us confused he used the word perplexity, I still associate that with "uniqueness" but I was just wrong since it just means that what is confusing to you, what clicks and what doesn't. 

Most of our class assignments were via Word docs so going to documentation through Git was good i guess. 

I first setup my environment on VScode from my cloned repo of the final, and ran each of the tests and some failed 
 

Below im going to attach my terminal output

## failures:
            engine::tests::bad_policy
            engine::tests::budget_wait
            engine::tests::gap
            engine::tests::wake
            tests::cpu_budget_limits_expensive_tasks
            tests::producer_follows_a_scheduled_arrival_time
            tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

test result: FAILED. 10 passed; 7 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.00s


I started with the READme file, things were kinda weird at first but I read the whole thing and took notes on my Ipad which i think I might add to the repo as well. My first point of confusion came from is the job a resource?? would worker in this case be consired a thread. The junior dev approach is FIFO? Bro what about important jobs? Okay yes workers are the threads. Is each successful getting of a job adding one to the budget???