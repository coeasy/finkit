# Portfolio Factor-Return Models

`factor_model(name)` is the model-family API for estimating asset or portfolio
exposures to canonical factor-return series. It is separate from
`factor_library(name)`, which evaluates single-security formula factors over
price/volume series or panels.

## Available specifications

| ID | Canonical factor columns | Source |
|---|---|---|
| `fama_french_3` | `mkt_rf`, `smb`, `hml` | [Kenneth French Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html) |
| `carhart_4` | `mkt_rf`, `smb`, `hml`, `umd` | [Carhart (1997)](https://doi.org/10.1111/j.1540-6261.1997.tb03808.x) |
| `fama_french_5` | `mkt_rf`, `smb`, `hml`, `rmw`, `cma` | [Kenneth French Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html) |
| `fama_french_6` | `mkt_rf`, `smb`, `hml`, `rmw`, `cma`, `umd` | [Kenneth French Data Library](https://mba.tuck.dartmouth.edu/pages/faculty/Ken.French/data_library.html) |
| `hou_xue_zhang_q4` | `mkt`, `me`, `ia`, `roe` | [Global-q](https://global-q.org/) |
| `hou_xue_zhang_q5` | `mkt`, `me`, `ia`, `roe`, `eg` | [Global-q](https://global-q.org/) |
| `liu_stambaugh_yuan_ch3` | `mkt`, `smb`, `vmg` | [Liu, Stambaugh, and Yuan (2019)](https://doi.org/10.1016/j.jfineco.2019.03.008) |
| `liu_stambaugh_yuan_ch4` | `mkt`, `smb`, `vmg`, `pmo` | [Liu, Stambaugh, and Yuan (2019)](https://doi.org/10.1016/j.jfineco.2019.03.008) |
| `pastor_stambaugh_4` | `mkt`, `smb`, `hml`, `liq_ps` | [Pástor and Stambaugh (2003)](https://doi.org/10.1086/374184) |
| `pastor_stambaugh_traded_4` | `mkt`, `smb`, `hml`, `liq_ps_traded` | [Authors' data library](https://faculty.chicagobooth.edu/lubos-pastor/data) |
| `stambaugh_yuan_4` | `mkt`, `smb`, `mgmt`, `perf` | [Stambaugh and Yuan (2017)](https://papers.ssrn.com/abstract=2626701) |
| `dhs_behavioral_3` | `mkt_rf`, `fin`, `pead` | [Daniel, Hirshleifer, and Sun (2020)](https://doi.org/10.1093/rfs/hhz069) |
| `fung_hsieh_7` | `snprf`, `scmlc`, `bd10ret`, `baamtsy`, `ptfsbd`, `ptfsfx`, `ptfscom` | [David Hsieh's Hedge Fund Data Library](https://people.duke.edu/~dah7/HFRFData.htm) |

Short aliases include `ff3`, `carhart4`, `ff5`, `ff6`, `q4`, `q5`, `ch3`, `ch4`, `ps4`, `ps4_traded`, `sy4`, `dhs_bf3`, and `fh7`.
`available_factor_models()` lists stable IDs; `factor_model_catalog()` returns
the factor order, model description, excess-return contract, and source URL.
For CH3/CH4, Finkit currently supplies the canonical specification and OLS fit
only. Callers provide already aligned factor-return series; the A-share sample
filters, breakpoints, delisting returns, and factor portfolio construction are
not recomputed by this API.

## Latent factor estimators

fit_apt_pca(returns, n_factors) estimates static asset loadings and latent
factor scores from a C-contiguous float64 matrix with shape time × assets.
This is a covariance-equivalent principal-components estimator for approximate
APT models, following the latent-factor extraction approach of
[Connor and Korajczyk (1986)](https://doi.org/10.1016/0304-405X(86)90027-9).
Rows with any non-finite return are omitted as a whole. The returned score row
is NaN for each omitted date. Loadings are unit length, factor scores are
centered-return projections, and the largest-magnitude loading in each
component is positive for deterministic sign selection.

~~~python
estimate = ta.fit_apt_pca(excess_returns, n_factors=3)
estimate["factors"]                 # time × factor
estimate["loadings"]                # asset × factor
estimate["eigenvalues"]
estimate["explained_variance_ratio"]
estimate["observations"]
~~~

The estimator computes the eigensystem in the smaller of the sample and
cross-sectional dimensions. It estimates factors from the supplied sample and
does not provide a rolling or out-of-sample transform API.

For characteristic-instrumented latent loadings, use
fit_ipca(returns, characteristics, n_factors). The returns input has shape
time × assets and the characteristics input has shape time × assets ×
characteristics. The model is r_it ≈ z_it' Γ f_t + ε_it, following
[Kelly, Pruitt, and Su (2019)](https://doi.org/10.1016/j.jfineco.2019.05.001).
Each finite return-characteristic pair is used; pairs with any non-finite
value are omitted. Dates with fewer valid pairs than n_factors are also
omitted. The model has no implicit intercept, so pass a constant characteristic
if required. Alternating least squares normalizes factor covariance to identity
and reports its final residual sum of squares, iteration count, and convergence
status. Loading columns use a deterministic sign convention based on the
largest-magnitude characteristic coefficient. The current normal-equation
solver accepts at most 512 characteristic-by-factor coefficients. The optional
ridge setting defaults to zero and changes the least-squares objective when
enabled.

~~~python
ipca = ta.fit_ipca(
    excess_returns,          # time × assets
    characteristic_panel,    # time × assets × characteristics
    n_factors=3,
)
ipca["factors"]
ipca["characteristic_loadings"]
ipca["fitted_returns"]
ipca["residuals"]
ipca["converged"]
~~~

Use point-in-time characteristics and returns with a shared date/security
ordering. The estimator performs in-sample fitting only and does not choose
factor count or enforce an out-of-sample split.

## Fit exposures

For a canonical model, use `factor_model(name)`. For a caller-defined academic or
user-licensed factor set (including arbitrary industry/style factor return
columns), use `fit_factor_exposures()`; it fits the same OLS contract without
assuming a vendor's factor names or definitions:

```python
fit = ta.fit_factor_exposures(
    asset_excess_returns,
    {"market": market, "industry_energy": industry_energy},
)
fit["exposures"]
```

This enables analysis with user-supplied Barra or other licensed factor series;
it does not reproduce any proprietary model, calculate vendor exposures, or
perform portfolio risk decomposition.

```python
import finkit as ta

model = ta.factor_model("carhart4")
fit = model.fit(
    asset_excess_returns,
    {
        "mkt_rf": market_excess,
        "smb": size,
        "hml": value,
        "umd": momentum,
    },
)

fit["alpha"]
fit["exposures"]
fit["r_squared"]
fit["residuals"]
fit["observations"]
```

All series must be one-dimensional, C-contiguous `float64` NumPy arrays with
matching date order, frequency, and return units. The dependent series must be
asset **excess returns**. The fitter does not rescale percentage-valued data or
subtract a risk-free series. Each required factor must be present exactly once;
missing or additional columns are errors. OLS includes an intercept and omits
rows where the asset return or any factor value is non-finite. Residuals retain
the original row positions, with NaN for omitted rows.

## Implementation boundary

The canonical specifications, caller-defined OLS exposure fitter, and local
factor-file readers are implemented in Rust and Python. They do not fetch
published factor files, align source calendars, build long-short portfolios, or
claim to reconstruct each paper's source dataset.
Those data connectors and portfolio-construction paths need versioned input
files, source-specific units and date rules, point-in-time accounting data, and
separate data-use review. In particular, q/q⁵ and Stambaugh–Yuan replication
and the Fung–Hsieh factors require their source series and construction
conventions; the catalog entry only fixes model columns and exposure fitting,
not a reconstruction of the published hedge-fund factor data.

## Factor data adapters

OpenAP uses a separate upstream client so Finkit does not package its code or
data. Install the upstream package separately, then pin a release or dataset
revision when reproducibility matters:

```python
openap = ta.openap_source(revision="Data-Release-2026.10")
catalog = openap.catalog()
signals = openap.signals(["BM", "Mom12m"])
returns = openap.portfolio_returns("quintiles_vw", predictors=["BM", "Mom12m"])
```

`signals()` and `portfolio_returns()` return the upstream pandas or Polars
objects. The 2026.10 OpenAP release contains 212 predictors and 114 placebo
series through 2025-12 and uses CRSP CIZ. OpenAP data are CC BY 4.0; the upstream
Python client is GPL-2.0. Finkit ships only a thin adapter and does not bundle
that dependency or redistribute its files. See the [OpenAP dataset releases and
schema](https://huggingface.co/datasets/OpenSourceAP/CrossSection) and the
[upstream Python client](https://github.com/mk0417/open-asset-pricing-download).

For Ken French and AQR data, pass a locally downloaded CSV/ZIP, Excel, Parquet,
or Feather file to `load_french_factor_data()`, `load_aqr_factor_data()`, or the
generic `read_factor_dataset()`. The named AQR loader requires a dataset ID,
vintage, frequency, and explicit source units; it preserves these in table
metadata and does not rescale values. The generic `load_aqr_dataset()` remains
available for files without a named catalog entry. These readers need optional
pandas support and do not guess column schemas, dates, or missing-value rules;
validate the source table before fitting a model.

For JKP, `load_jkp_dataset(path, dataset_kind="factor_returns", revision=...)`
reads a locally downloaded factor, portfolio, industry, reference, or
WRDS-derived table and attaches its dataset kind, revision, source, and data
license to the returned pandas table. Precomputed public JKP tables are marked
CC BY-NC 4.0; stock returns and firm characteristics are marked as subject to
WRDS/vendor terms. The adapter does not download or bundle JKP files, enumerate
the live 153-characteristic catalog, or rebuild the portfolios.

The adapters do not construct portfolios or fetch WRDS/CRSP fundamentals.
Factor files and datasets are revised over time, so keep the source URL,
retrieval date, checksum, data vintage, market, frequency, and unit convention
with each imported table. See the [factor-library completion
plan](FACTOR_LIBRARIES_COMPLETION_PLAN_2026-11-26.md) for remaining source and
portfolio reconstruction work.
