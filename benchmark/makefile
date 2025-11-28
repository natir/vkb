
full_partition = annotation annotation-genome annotation-genome-sample annotation-sample annotation-sample-genome genome genome-annotation genome-annotation-sample sample sample-annotation sample-annotation-genome sample-genome
no_sample_partition = annotation annotation-genome genome genome-annotation

# Args
# 1: benchmark output path
# 2: number of sample
# 3: input file extension
# 4: list of partition name
# 5: data prefix
# 6: extract argument
define hyperfine_cmd
	hyperfine --export-json $(1) \
	-p "rm -rf ../catalog; ./bin/vkb_default -w ../catalog init -i uuid3" \
	$(foreach part,$(4), \
		-n $(part) \
		"./bin/vkb_default -w ../catalog csv2unified -i data/$(5)/$(2).$(3) -t variant -t genotyping -t symptom -t coverage -t gnomad -t clinvar -t vep -t annotsv -t aggregation -p $(part) $(6)" \
	) \

endef

.PRECIOUS: data/unified_full/%
data/unified_full/%:
	@echo "Make $(@)"
	@$(eval number_sample=$(word 1,$(subst ., , $(*))))
	@$(eval format=$(word 2,$(subst ., , $(*))))
	@mkdir -p data/unified_full
	@uv --project ../examples/ run generator unified -o $(@) -a Gnomad -a Clinvar -a VepSnpeff -a AnnotSv -f ${format} -v $$(( ${number_sample} * 1000 )) -s ${number_sample} -c 40 -n t

.PRECIOUS: data/unified/%
data/unified/%:
	@echo "Make $(@)"
	@$(eval number_sample=$(word 1,$(subst ., , $(*))))
	@$(eval format=$(word 2,$(subst ., , $(*))))
	@mkdir -p data/unified
	@uv --project ../examples/ run generator unified -o $(@) -a Gnomad -a Clinvar -a VepSnpeff -a AnnotSv -f $(format) -v $$(( $(number_sample) * 1000 )) -s $(number_sample) -c 40


# Args
# 1: format
define csv2unified_rule
result/$1/%/csv2unified_full.json: data/unified_full/%.$1 bin/vkb_default
	@echo "Make $$(@)"
	@ulimit -n 1048576
	@mkdir -p result/$1/$$(*)
	@$$(info hyperfine_cmd,$$(@),$$(*),$1,$$(full_partition),unified_full,)
	@$$(call hyperfine_cmd,$$(@),$$(*),$1,$$(full_partition),unified_full,)
	@rm -rf catalog

result/$1/%/csv2unified.json: data/unified/%.$1 bin/vkb_default
	@echo "Make $$(@)"
	@ulimit -n 1048576
	@mkdir -p result/$1/$$(*)
	@$$(call hyperfine_cmd,$$(@),$$(*),$1,$$(no_sample_partition),unified,-c sample_name -c genotype)
	@rm -rf catalog

endef

#$(foreach format,csv parquet,$(info $(call csv2unified_rule,$(format))))
$(foreach format,csv parquet,$(eval $(call csv2unified_rule,$(format))))

bin/vkb_default:
	@echo "Make $(@)"
	@mkdir -p bin
	@cargo build --manifest-path ../crates/Cargo.toml --release
	@cp ../crates/target/release/vkb $(@)

bin/vkb_rest_api:
	@echo "Make $(@)"
	@mkdir -p bin
	@cargo build --manifest-path ../crates/Cargo.toml --release --features rest_api
	@cp ../crates/target/release/vkb $(@)

.PHONY: all_csv2unified clean all

all_csv2unified_full: $(foreach format,csv parquet,$(foreach n,5 10 50 100, result/$(format)/$(n)/csv2unified_full.json))
all_csv2unified: $(foreach format,csv parquet,$(foreach n,5 10 50 100, result/$(format)/$(n)/csv2unified.json))

all: all_csv2unified_full all_csv2unified

clean:
	@echo "Make $(@)"
	@rm -rf data bin catalog
